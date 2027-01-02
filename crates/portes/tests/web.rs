use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderValue, Request, StatusCode};
use axum::middleware::{self, Next};
use axum::response::Response;
use espigol_operacions::proves::{
    AtzarDeProva, Entrada, MagatzemEnMemoria, entrada, persona, soci,
};
use espigol_operacions::{Acces, Cataleg, Copia, Mode, Porta, Rol, TipusSoci, empremta_de};
use espigol_portes::cli::VERSIO;
use espigol_portes::web::{PAGINES, rutes};
use tower::ServiceExt;

const AQUI: &str = "127.0.0.1:8127";

fn web(rol: Rol) -> (Router, Arc<MagatzemEnMemoria>) {
    web_de(1, "Aina", TipusSoci::Patrocinador, &[rol])
}

/// Una web on aquest soci ja ha entrat i ja ha confirmat les seves dades.
fn web_de(
    numero: u32,
    alies: &str,
    tipus: TipusSoci,
    rols: &[Rol],
) -> (Router, Arc<MagatzemEnMemoria>) {
    let e = entrada();
    let sessio = e.magatzem.posa_sessio(soci(numero, alies, tipus, rols));
    (amb_sessio(&e, &sessio), e.magatzem)
}

/// La web com la veu un navegador que duu aquesta sessió.
fn amb_sessio(e: &Entrada, sessio: &str) -> Router {
    let galeta: HeaderValue = format!("altra=x; espigol_sessio={sessio}").parse().unwrap();
    rutes(e.cataleg.clone(), e.acces.clone()).layer(middleware::from_fn(
        move |mut peticio: Request<Body>, seguent: Next| {
            let galeta = galeta.clone();
            async move {
                peticio.headers_mut().insert("cookie", galeta);
                seguent.run(peticio).await
            }
        },
    ))
}

async fn crida(web: &Router, peticio: Request<Body>) -> (StatusCode, String) {
    let resposta = web.clone().oneshot(peticio).await.unwrap();
    let codi = resposta.status();
    let cos = to_bytes(resposta.into_body(), 1 << 20).await.unwrap();
    (codi, String::from_utf8(cos.to_vec()).unwrap())
}

async fn mira(web: &Router, adreca: &str) -> (StatusCode, String) {
    let peticio = Request::get(adreca).header("host", AQUI);
    crida(web, peticio.body(Body::empty()).unwrap()).await
}

async fn envia(web: &Router, origen: Option<&str>, cos: &str) -> (StatusCode, String) {
    envia_a(web, "any.obre", origen, cos).await
}

async fn envia_a(web: &Router, nom: &str, origen: Option<&str>, cos: &str) -> (StatusCode, String) {
    let mut peticio = Request::post(format!("/operacio/{nom}"))
        .header("host", AQUI)
        .header("content-type", "application/x-www-form-urlencoded");
    if let Some(origen) = origen {
        peticio = peticio.header("origin", origen);
    }
    crida(web, peticio.body(Body::from(cos.to_owned())).unwrap()).await
}

const D_AQUI: Option<&str> = Some("http://127.0.0.1:8127");

/// La regla del projecte: tota operació té interfície web.
#[tokio::test]
async fn tota_operacio_te_pagina() {
    let (web, _) = web(Rol::Administrador);
    for d in Cataleg::totes() {
        let (codi, html) = mira(&web, &format!("/operacio/{}", d.nom)).await;
        assert_eq!(codi, StatusCode::OK, "{} no té pàgina web", d.nom);
        for camp in &d.camps {
            assert!(
                html.contains(&format!("name=\"{}\"", camp.nom)),
                "a la pàgina de {} hi falta «{}»",
                d.nom,
                camp.nom
            );
        }
    }
    for (nom, _) in PAGINES {
        assert!(
            Cataleg::totes().iter().any(|d| d.nom == *nom),
            "{nom} té pàgina però no és al catàleg"
        );
    }
}

#[tokio::test]
async fn primer_ensenya_com_quedaria_i_despres_desa() {
    let (web, magatzem) = web(Rol::Administrador);
    let dades = "any=2027&corrent=1234%2C56&inversio=2000";

    let (codi, html) = envia(&web, D_AQUI, dades).await;
    assert_eq!(codi, StatusCode::OK);
    assert!(html.contains("1.234,56 €") && html.contains("Confirma i desa"));
    assert!(magatzem.registre().is_empty());

    let (codi, html) = envia(&web, D_AQUI, &format!("{dades}&_confirma=si")).await;
    assert_eq!(codi, StatusCode::OK);
    assert!(html.contains("Desat."));
    assert_eq!(magatzem.registre()[0].porta, "web");

    let (_, html) = mira(&web, "/operacio/any.mostra?any=2027").await;
    assert!(html.contains("1.234,56 €"));
}

#[tokio::test]
async fn una_adreca_no_desa_mai_res() {
    let (web, magatzem) = web(Rol::Administrador);
    mira(
        &web,
        "/operacio/any.obre?any=2027&corrent=1&inversio=2&_confirma=si",
    )
    .await;
    assert!(magatzem.registre().is_empty());
}

#[tokio::test]
async fn una_altra_web_no_hi_pot_entrar() {
    let (web, magatzem) = web(Rol::Administrador);
    let dades = "any=2027&corrent=1&inversio=2&_confirma=si";
    for origen in [Some("http://dolent.example"), Some("null"), None] {
        let (codi, _) = envia(&web, origen, dades).await;
        assert_eq!(codi, StatusCode::FORBIDDEN, "{origen:?}");
    }
    let peticio = Request::get("/").header("host", "dolent.example");
    let (codi, _) = crida(&web, peticio.body(Body::empty()).unwrap()).await;
    assert_eq!(codi, StatusCode::FORBIDDEN);
    assert!(magatzem.registre().is_empty());
}

#[tokio::test]
async fn el_que_s_escriu_no_es_torna_codi() {
    let (web, _) = web(Rol::Administrador);
    let (codi, html) = mira(&web, "/operacio/any.mostra?any=%3Cscript%3E").await;
    assert_eq!(codi, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(!html.contains("<script>"));
}

#[tokio::test]
async fn un_soci_no_veu_les_operacions_d_administrador() {
    let (web, magatzem) = web_de(2, "Biel", TipusSoci::Productor, &[]);
    let (_, html) = mira(&web, "/").await;
    assert!(html.contains("any.mostra") && !html.contains("any.obre"));
    let (codi, _) = envia(&web, D_AQUI, "any=2027&corrent=1&inversio=2&_confirma=si").await;
    assert_eq!(codi, StatusCode::FORBIDDEN);
    assert!(magatzem.registre().is_empty());
}

#[tokio::test]
async fn els_camps_surten_ben_escrits() {
    let (web, _) = web(Rol::Administrador);
    let (_, html) = mira(&web, "/operacio/any.obre").await;
    assert!(html.contains(">Inversió<") && html.contains(">Despesa corrent<"));
    assert!(!html.contains(">inversio<"));
    let (_, html) = envia(&web, D_AQUI, "any=2027&corrent=1").await;
    assert!(html.contains("falta «Inversió»"), "{html}");
}

#[tokio::test]
async fn per_mostrar_un_any_es_tria_d_una_llista_i_despres_es_torna_enrere() {
    let (web, _) = web(Rol::Administrador);
    let (_, html) = mira(&web, "/operacio/any.mostra").await;
    assert!(html.contains("Encara no hi ha cap any obert"));

    for any in ["2027", "2028"] {
        let dades = format!("any={any}&corrent=1&inversio=2&_confirma=si");
        envia(&web, D_AQUI, &dades).await;
    }
    let (_, html) = mira(&web, "/operacio/any.mostra").await;
    let (nou, vell) = (html.find("<option>2028"), html.find("<option>2027"));
    assert!(nou.is_some() && vell.is_some() && nou < vell, "{html}");

    let (_, html) = mira(&web, "/operacio/any.mostra?any=2027").await;
    assert!(html.contains("<h2>Any 2027</h2>"));
    assert!(
        !html.contains("<form") && !html.contains("<button"),
        "{html}"
    );
    assert!(html.contains("href=\"/operacio/any.mostra\">Enrere"));
}

#[tokio::test]
async fn cada_any_de_la_llista_duu_al_seu_detall_i_enrere_torna_a_la_llista() {
    let (web, _) = web(Rol::Administrador);
    for any in ["2027", "2028"] {
        let dades = format!("any={any}&corrent=1&inversio=2&_confirma=si");
        envia(&web, D_AQUI, &dades).await;
    }
    let (_, llista) = mira(&web, "/operacio/any.llista").await;
    for any in ["2027", "2028"] {
        let (abans, _) = llista
            .split_once(&format!("\">{any}</a>"))
            .unwrap_or_else(|| panic!("{any} no té enllaç: {llista}"));
        let enllac = abans
            .rsplit_once("href=\"")
            .unwrap()
            .1
            .replace("&amp;", "&");
        let (codi, html) = mira(&web, &enllac).await;
        assert_eq!(codi, StatusCode::OK);
        assert!(html.contains(&format!("<h2>Any {any}</h2>")), "{html}");
        assert!(
            html.contains("href=\"/operacio/any.llista\">Enrere"),
            "{html}"
        );
    }

    // L'adreça la pot escriure qualsevol: només s'hi accepten operacions.
    let (_, html) = mira(
        &web,
        "/operacio/any.mostra?any=2027&_des_de=//dolent.example",
    )
    .await;
    assert!(!html.contains("dolent.example"), "{html}");
}

/// Tot el que una pàgina demana ha de ser dins el programa, i mai a fora.
#[tokio::test]
async fn el_logo_i_l_estil_surten_del_mateix_programa() {
    let (web, _) = web(Rol::Administrador);
    let (_, html) = mira(&web, "/").await;
    let (_, css) = mira(&web, "/estatics/estil.css").await;
    let html = html + &css;
    let mut demanats = 0;
    for tros in html.split(['"']).filter(|t| t.starts_with("/estatics/")) {
        let peticio = Request::get(tros).header("host", AQUI);
        let resposta = web
            .clone()
            .oneshot(peticio.body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resposta.status(), StatusCode::OK, "{tros}");
        demanats += 1;
    }
    assert_eq!(demanats, 7, "cinc de la pàgina i dues lletres");
    assert!(!html.contains("http://") && !html.contains("https://"));
}

const BIEL: &str = "nom=Biel&llinatges=Inventat&alies=Biel&tipus=productor&alta=2021-05-01&nif=12345678Z&mobil=600111222&_confirma=si";

/// Una web amb dos socis: n'Aina és l'1 i en Biel, el 2.
async fn web_amb_socis() -> (Router, Arc<MagatzemEnMemoria>) {
    let (web, magatzem) = web(Rol::Administrador);
    let (codi, html) = envia_a(&web, "soci.crea", D_AQUI, BIEL).await;
    assert_eq!(codi, StatusCode::OK, "{html}");
    (web, magatzem)
}

#[tokio::test]
async fn de_la_llista_es_va_a_la_fitxa_i_d_alla_a_canviar_la() {
    let (web, _) = web_amb_socis().await;
    let (_, llista) = mira(&web, "/operacio/soci.llista").await;
    assert!(llista.contains(">#2 · Biel</a>") && !llista.contains("12345678Z"));

    let (_, fitxa) = mira(&web, "/operacio/soci.mostra?soci=2").await;
    assert!(fitxa.contains("12345678Z") && fitxa.contains("+34600111222"));
    for nom in ["soci.canvia", "soci.rols", "soci.baixa"] {
        assert!(fitxa.contains(&format!("href=\"/operacio/{nom}?soci=2\"")));
    }

    let (_, canvia) = mira(&web, "/operacio/soci.canvia?soci=2").await;
    for valor in ["Biel", "12345678Z", "+34600111222", "2021-05-01"] {
        assert!(
            canvia.contains(&format!("value=\"{valor}\"")),
            "{valor}: {canvia}"
        );
    }
    assert!(canvia.contains("<option value=\"productor\" selected>Productor"));
    assert!(canvia.contains("type=\"hidden\" name=\"soci\" value=\"2\""));
    assert!(!canvia.contains("disabled"));
}

#[tokio::test]
async fn sense_triar_el_soci_no_es_pot_canviar_cap_fitxa() {
    let (web, magatzem) = web_amb_socis().await;
    let abans = magatzem.registre().len();
    let (_, html) = mira(&web, "/operacio/soci.canvia").await;
    assert!(html.contains("Tria el soci") && html.contains("2 · Biel"));
    let desactivats = html.matches(" disabled>").count();
    assert_eq!(desactivats, 10, "tots els camps menys el soci: {html}");

    // I encara que algú ho enviï igualment.
    let buida = "soci=2&nom=Gabriel&llinatges=X&alies=Biel&nif=&mobil=&_confirma=si";
    let (codi, _) = envia_a(&web, "soci.canvia", D_AQUI, buida).await;
    assert_eq!(codi, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(magatzem.registre().len(), abans);
}

#[tokio::test]
async fn una_fitxa_es_canvia_i_la_segona_persona_rep_un_avis() {
    let (web, _) = web_amb_socis().await;
    let canvi = "soci=2&versio=1&nom=Gabriel&mobil=";
    let (_, html) = envia_a(&web, "soci.canvia", D_AQUI, canvi).await;
    assert!(
        html.contains("Nom, Mòbil") && html.contains("Confirma i desa"),
        "{html}"
    );
    let desa = format!("{canvi}&_confirma=si");
    let (_, html) = envia_a(&web, "soci.canvia", D_AQUI, &desa).await;
    assert!(
        html.contains("Desat.") && html.contains("href=\"/operacio/soci.mostra?soci=2\">Enrere")
    );
    let (codi, html) = envia_a(&web, "soci.canvia", D_AQUI, &desa).await;
    assert_eq!(codi, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(html.contains("algú ha canviat aquesta fitxa"));
}

#[tokio::test]
async fn una_dada_personal_no_es_llegeix_mai_d_una_adreca() {
    let (web, _) = web_amb_socis().await;
    for nom in ["soci.crea?", "soci.canvia?", "soci.canvia?soci=1&"] {
        let adreca = format!("/operacio/{nom}nif=00000000T&mobil=699999999&correu=secret");
        let (_, html) = mira(&web, &adreca).await;
        for dada in ["00000000T", "699999999", "secret"] {
            assert!(!html.contains(dada), "{adreca}");
        }
    }
}

#[tokio::test]
async fn el_navegador_no_guarda_cap_pagina() {
    let (web, _) = web(Rol::Administrador);
    for adreca in ["/", "/operacio/soci.llista", "/operacio/no.hi.es"] {
        let peticio = Request::get(adreca).header("host", AQUI);
        let resposta = web
            .clone()
            .oneshot(peticio.body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resposta.headers()["cache-control"], "no-store", "{adreca}");
    }
}

#[tokio::test]
async fn els_rols_que_ja_te_un_soci_surten_escrits() {
    let (web, _) = web_amb_socis().await;
    let (_, html) = mira(&web, "/operacio/soci.rols").await;
    assert!(html.contains("Tria el soci"));
    let (codi, _) = envia_a(&web, "soci.rols", D_AQUI, "soci=1&rols=&_confirma=si").await;
    assert_eq!(
        codi,
        StatusCode::UNPROCESSABLE_ENTITY,
        "sense triar el soci"
    );

    let (_, html) = mira(&web, "/operacio/soci.rols?soci=1").await;
    assert!(html.contains("<h2>Soci #1 · Aina</h2>"), "{html}");
    assert!(html.contains("value=\"administrador\""));

    let dos = "soci=1&versio=1&rols=administrador%2C+tresorer&_confirma=si";
    let (codi, html) = envia_a(&web, "soci.rols", D_AQUI, dos).await;
    assert_eq!(codi, StatusCode::OK, "{html}");
    let (_, html) = mira(&web, "/operacio/soci.rols?soci=1").await;
    assert!(html.contains("administrador") && html.contains("tresorer, administrador"));

    // Una pàgina oberta d'abans no pot trepitjar el canvi.
    let (codi, _) = envia_a(&web, "soci.rols", D_AQUI, dos).await;
    assert_eq!(codi, StatusCode::UNPROCESSABLE_ENTITY);
}

/// Fa una petició sense cap sessió i torna la resposta sencera.
async fn resposta(web: &Router, metode: &str, adreca: &str, origen: Option<&str>) -> Response {
    let mut peticio = Request::builder()
        .method(metode)
        .uri(adreca)
        .header("host", AQUI);
    if let Some(origen) = origen {
        peticio = peticio.header("origin", origen);
    }
    let peticio = peticio.body(Body::empty()).unwrap();
    web.clone().oneshot(peticio).await.unwrap()
}

/// Una web amb en Biel, que encara no ha confirmat res, i un enllaç seu.
fn amb_enllac() -> (Entrada, String) {
    let e = entrada();
    let mut biel = soci(2, "Biel", TipusSoci::Productor, &[]);
    biel.nif = Some("12345678Z".parse().unwrap());
    biel.mobil = Some("600111222".parse().unwrap());
    biel.confirmat = None;
    e.magatzem.posa_sessio(biel);
    let aina = persona("Aina", Rol::Administrador);
    let enllac = e.acces.enllac_emergencia(&aina, 2).unwrap().adreca;
    let cami = enllac.strip_prefix("http://127.0.0.1:8127").unwrap();
    (e, cami.to_owned())
}

#[tokio::test]
async fn sense_sessio_no_es_veu_cap_operacio() {
    let e = entrada();
    let web = rutes(e.cataleg.clone(), e.acces.clone());
    let mut adreces = vec!["/".to_owned()];
    adreces.extend(
        Cataleg::totes()
            .iter()
            .map(|d| format!("/operacio/{}", d.nom)),
    );
    for adreca in adreces {
        for (metode, origen) in [("GET", None), ("POST", D_AQUI)] {
            if adreca == "/" && metode == "POST" {
                continue;
            }
            let r = resposta(&web, metode, &adreca, origen).await;
            assert_eq!(r.status(), StatusCode::UNAUTHORIZED, "{metode} {adreca}");
            assert_eq!(r.headers()["cache-control"], "no-store");
        }
    }
    let (codi, html) = mira(&amb_sessio(&e, "inventada"), "/").await;
    assert_eq!(codi, StatusCode::UNAUTHORIZED);
    assert!(html.contains("Escriu «entrar» al WhatsApp"));
}

#[tokio::test]
async fn l_enllac_ensenya_l_alies_i_el_boto_hi_entra_un_sol_cop() {
    let (e, enllac) = amb_enllac();
    let web = rutes(e.cataleg.clone(), e.acces.clone());
    for _ in 0..2 {
        let r = resposta(&web, "GET", &enllac, None).await;
        assert_eq!(r.headers()["referrer-policy"], "same-origin");
        assert!(r.headers().get("set-cookie").is_none());
        let (_, html) = mira(&web, &enllac).await;
        assert!(html.contains("Entra com a Biel") && !html.contains("12345678Z"));
    }
    // Una altra web no hi pot fer entrar ningú, ni gasta l'enllaç.
    for origen in [None, Some("null"), Some("http://dolent.example")] {
        let r = resposta(&web, "POST", &enllac, origen).await;
        assert_eq!(r.status(), StatusCode::FORBIDDEN);
    }
    let r = resposta(&web, "POST", &enllac, D_AQUI).await;
    assert_eq!(r.status(), StatusCode::SEE_OTHER);
    let galeta = r.headers()["set-cookie"].to_str().unwrap();
    for tros in ["HttpOnly", "SameSite=Lax", "Max-Age=604800", "Path=/"] {
        assert!(galeta.contains(tros), "{galeta}");
    }
    for metode in ["GET", "POST"] {
        let r = resposta(&web, metode, &enllac, D_AQUI).await;
        assert_eq!(r.status(), StatusCode::GONE);
    }
}

#[tokio::test]
async fn fins_que_no_confirma_les_dades_no_veu_res_mes() {
    let (e, _) = amb_enllac();
    let web = amb_sessio(&e, "sessio-2");
    for adreca in ["/", "/operacio/any.llista", "/operacio/dades.mostra"] {
        let r = resposta(&web, "GET", adreca, None).await;
        assert_eq!(r.status(), StatusCode::SEE_OTHER, "{adreca}");
        assert_eq!(r.headers()["location"], "/operacio/dades.canvia");
    }
    let (_, html) = mira(&web, "/operacio/dades.canvia?nif=00000000T&nom=Fals").await;
    assert!(html.contains("value=\"12345678Z\"") && html.contains("+34600111222"));
    assert!(!html.contains("00000000T") && !html.contains("Fals"));
    let surt = "action=\"/surt\"><button>Cancel·lar</button>";
    assert!(html.contains(surt) && !html.contains("Enrere"));

    let (codi, _) = envia_a(&web, "dades.canvia", D_AQUI, "nom=&nif=").await;
    assert_eq!(codi, StatusCode::UNPROCESSABLE_ENTITY, "sense la versió");
    let (codi, html) = envia_a(&web, "dades.canvia", D_AQUI, "versio=1&nif=dolent").await;
    assert_eq!(codi, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(html.contains("«NIF» no està ben escrit"));
    assert_eq!(mira(&web, "/").await.0, StatusCode::SEE_OTHER);

    let (codi, html) = envia_a(&web, "dades.canvia", D_AQUI, "versio=1&nom=Gabriel").await;
    assert_eq!(codi, StatusCode::OK);
    assert!(html.contains("Desat.") && html.contains("Enrere"), "{html}");
    let (codi, html) = mira(&web, "/").await;
    assert_eq!(codi, StatusCode::OK);
    assert!(html.contains("Has entrat com a Biel"));
    // Quan ja les ha confirmades, cancel·lar no el treu de la web.
    let (_, html) = mira(&web, "/operacio/dades.canvia").await;
    assert!(html.contains("href=\"/\">Cancel·lar</a>") && !html.contains("/surt"));
}

#[tokio::test]
async fn sortir_i_la_baixa_valen_a_la_pagina_seguent() {
    let (web, magatzem) = web(Rol::Administrador);
    let r = resposta(&web, "POST", "/surt", D_AQUI).await;
    assert!(
        r.headers()["set-cookie"]
            .to_str()
            .unwrap()
            .contains("Max-Age=0")
    );
    assert_eq!(mira(&web, "/").await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(magatzem.entrades(), [0, 0, 0]);

    let e = entrada();
    let sessio = e
        .magatzem
        .posa_sessio(soci(2, "Biel", TipusSoci::Productor, &[]));
    let web = amb_sessio(&e, &sessio);
    assert_eq!(mira(&web, "/").await.0, StatusCode::OK);
    let baixa = serde_json::json!({"soci": 2, "data": "2099-01-01"});
    let aina = persona("Aina", Rol::Administrador);
    e.cataleg
        .executa(&aina, Porta::Web, "soci.baixa", baixa, Mode::Desa)
        .unwrap();
    assert_eq!(mira(&web, "/").await.0, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn l_administrador_veu_a_l_inici_qui_s_ha_canviat_el_nif() {
    let e = entrada();
    let admin = soci(1, "Aina", TipusSoci::Patrocinador, &[Rol::Administrador]);
    let aina = amb_sessio(&e, &e.magatzem.posa_sessio(admin));
    let productor = soci(2, "Biel", TipusSoci::Productor, &[]);
    let biel = amb_sessio(&e, &e.magatzem.posa_sessio(productor));
    assert!(!mira(&aina, "/").await.1.contains("es va canviar el NIF"));
    envia_a(&biel, "dades.canvia", D_AQUI, "versio=1&nif=12345678Z").await;
    let (_, html) = mira(&aina, "/").await;
    assert!(html.contains("Biel</a> es va canviar el NIF") && !html.contains("12345678Z"));
    assert!(!mira(&biel, "/").await.1.contains("es va canviar el NIF"));
}

#[tokio::test]
async fn qui_diu_que_no_es_aquell_soci_gasta_l_enllac_i_no_hi_entra() {
    let (e, enllac) = amb_enllac();
    let web = rutes(e.cataleg.clone(), e.acces.clone());
    let (_, html) = mira(&web, &enllac).await;
    let no = format!("{enllac}/no");
    assert!(html.contains("No som Biel") && html.contains(&format!("action=\"{no}\"")));

    let r = resposta(&web, "POST", &no, Some("http://dolent.example")).await;
    assert_eq!(r.status(), StatusCode::FORBIDDEN);
    assert_eq!(
        resposta(&web, "GET", &enllac, None).await.status(),
        StatusCode::OK
    );

    let r = resposta(&web, "POST", &no, D_AQUI).await;
    assert_eq!(r.status(), StatusCode::OK);
    assert!(r.headers().get("set-cookie").is_none());
    for adreca in [&enllac, &no] {
        let r = resposta(&web, "POST", adreca, D_AQUI).await;
        assert_eq!(r.status(), StatusCode::GONE);
    }
}

#[tokio::test]
async fn el_registre_surt_de_seguida_amb_l_abans_i_l_ara() {
    let (web, _) = web(Rol::Administrador);
    envia_a(
        &web,
        "soci.canvia",
        D_AQUI,
        "soci=1&versio=1&nom=Nova&_confirma=si",
    )
    .await;
    let (codi, html) = mira(&web, "/operacio/registre.mostra").await;
    assert_eq!(codi, StatusCode::OK);
    assert!(
        html.contains("<th scope=\"row\">Nom</th><td>Aina</td><td>Nova</td>"),
        "{html}"
    );
    assert!(!html.contains("Canvis més antics"));

    let (_, html) = mira(&web, "/operacio/registre.mostra?soci=1&abans_de=").await;
    assert!(html.contains("<option value=\"1\" selected>"));
    let (_, html) = mira(&web, "/operacio/registre.mostra?abans_de=1").await;
    assert!(html.contains("No hi ha cap canvi."));
}

#[tokio::test]
async fn mentre_es_repassa_una_copia_la_web_es_tancada_per_a_tothom() {
    let (web, magatzem) = web(Rol::Administrador);
    // La web ja estava engegada.
    assert_eq!(mira(&web, "/").await.0, StatusCode::OK);
    magatzem.posa_recuperada(1);
    for adreca in ["/", "/operacio/any.llista", "/entra/qualsevol"] {
        let (codi, html) = mira(&web, adreca).await;
        assert_eq!(codi, StatusCode::SERVICE_UNAVAILABLE, "{adreca}");
        assert!(html.contains("Espígol està tancat"));
    }
    envia(&web, D_AQUI, "any=2027&corrent=1&inversio=2&_confirma=si").await;
    assert!(magatzem.registre().is_empty());
    assert_eq!(mira(&web, "/estatics/estil.css").await.0, StatusCode::OK);
}

#[tokio::test]
async fn la_salut_diu_la_versio_i_si_es_tancat() {
    let e = entrada();
    let web = || rutes(e.cataleg.clone(), e.acces.clone());
    let (codi, text) = mira(&web(), "/salut").await;
    assert_eq!((codi, text.as_str()), (StatusCode::OK, VERSIO));

    let ja_mirada = web();
    mira(&ja_mirada, "/salut").await;
    e.magatzem.posa_recuperada(1);
    assert_eq!(mira(&ja_mirada, "/salut").await.1, VERSIO, "es guarda");
    let (codi, text) = mira(&web(), "/salut").await;
    assert_eq!((codi, text), (StatusCode::OK, format!("{VERSIO} tancat")));
}

#[tokio::test]
async fn l_adreca_publica_nomes_val_amb_https() {
    const NOM: &str = "espigol.example";
    let e = entrada();
    let acces = Acces::nou(
        e.magatzem.clone(),
        e.rellotge.clone(),
        Arc::new(AtzarDeProva::default()),
        "https://espigol.example/",
    );
    let web = rutes(e.cataleg.clone(), Arc::new(acces));
    let prova = |metode: &str, nom: &str, origen: Option<&str>| {
        let mut peticio = Request::builder()
            .method(metode)
            .uri("/surt")
            .header("host", nom);
        if let Some(origen) = origen {
            peticio = peticio.header("origin", origen);
        }
        let peticio = peticio.body(Body::empty()).unwrap();
        let web = web.clone();
        async move { crida(&web, peticio).await.0 != StatusCode::FORBIDDEN }
    };
    assert!(prova("POST", NOM, Some("https://espigol.example")).await);
    assert!(prova("GET", NOM, None).await);
    assert!(prova("POST", AQUI, D_AQUI).await);

    assert!(!prova("POST", NOM, None).await);
    assert!(!prova("POST", NOM, Some("http://espigol.example")).await);
    assert!(!prova("POST", NOM, D_AQUI).await);
    assert!(!prova("POST", AQUI, Some("https://espigol.example")).await);
    assert!(!prova("GET", "altra.example", None).await);
    assert!(!prova("GET", "espigol.example:81", None).await);
}

#[tokio::test]
async fn l_assaig_es_desa_amb_un_sol_boto() {
    let (web, magatzem) = web(Rol::Administrador);
    let (_, html) = mira(&web, "/").await;
    assert!(html.contains("Encara no s") && !html.contains("/operacio/copia.provada"));
    magatzem.posa_copia(Copia {
        quan: 1_800_000_000,
        socis: 1,
        anys: 0,
        clau: "clau".into(),
        codi_empremta: empremta_de("ABCDEF"),
        assajada: None,
        sortida: None,
    });
    let (codi, html) = envia_a(&web, "copia.provada", D_AQUI, "codi=ABCDEG").await;
    assert_eq!(codi, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(html.contains("No pot ser"));
    let (codi, html) = envia_a(&web, "copia.provada", D_AQUI, "codi=abcdef").await;
    assert_eq!(codi, StatusCode::OK);
    assert!(html.contains("Apuntat") && !html.contains("Toca assajar"));
}
