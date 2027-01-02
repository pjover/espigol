//! La web: pàgines HTML fetes damunt el catàleg.
//!
//! Qui és cadascú surt de la seva sessió, que es mira a cada petició. Només
//! escolta en aquest ordinador: l'HTTPS el posa un altre programa, al davant.

use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use askama::Template;
use axum::extract::{Form, Path, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Extension, Router};
use espigol_operacions::{
    Acces, Camp, Cataleg, Definicio, Error, Fila, Identitat, Informe, Mode, Porta, Qui, Resposta,
    Seccio, TANCAT, TipusCamp, TipusSoci,
};
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tokio::sync::Mutex;

use crate::cli::VERSIO as VERSIO_DEL_PROGRAMA;

/// Com és la pàgina d'una operació.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pagina {
    /// Un formulari fet tot sol a partir del catàleg.
    Formulari,
    /// El mateix, però s'emplena amb la fitxa del soci que s'ha triat.
    Fitxa,
    /// S'emplena amb les dades de qui la mira, i es desa amb un sol botó.
    MevesDades,
    /// El registre: surt de seguida, i damunt es pot triar un soci.
    Registre,
    /// Les còpies de seguretat: què se'n sap, i on s'escriu el codi de l'assaig.
    Copies,
}

/// La pàgina de cada operació. Una operació que no hi sigui no surt a la web, i
/// la prova `tota_operacio_te_pagina` falla.
pub const PAGINES: &[(&str, Pagina)] = &[
    ("any.obre", Pagina::Formulari),
    ("any.mostra", Pagina::Formulari),
    ("any.llista", Pagina::Formulari),
    ("dades.canvia", Pagina::MevesDades),
    ("dades.mostra", Pagina::Formulari),
    ("soci.crea", Pagina::Formulari),
    ("soci.llista", Pagina::Formulari),
    ("soci.mostra", Pagina::Formulari),
    ("soci.canvia", Pagina::Fitxa),
    ("soci.rols", Pagina::Fitxa),
    ("soci.baixa", Pagina::Formulari),
    ("soci.reactiva", Pagina::Formulari),
    ("registre.mostra", Pagina::Registre),
    (COPIES, Pagina::Copies),
    (ASSAIG, Pagina::Copies),
];

/// El nom del botó de confirmar. El guió baix evita que sigui el d'una dada.
const CONFIRMA: &str = "_confirma";

/// De quina operació es ve, per saber on ha de tornar «Enrere».
const DES_DE: &str = "_des_de";

/// Els camps que la pàgina d'una fitxa tracta a part.
const SOCI: &str = "soci";
const VERSIO: &str = "versio";

/// Les dues operacions que van a la pàgina de les còpies.
const COPIES: &str = "copia.mostra";
const ASSAIG: &str = "copia.provada";

type Valors = HashMap<String, String>;

/// On va qui ha entrat i encara no ha repassat les seves dades.
const LES_MEVES_DADES: &str = "/operacio/dades.canvia";
const SALUT: &str = "/salut";
/// Qualsevol pot demanar si el programa va bé, i per saber-ho ho ha de llegir
/// tot: per això la resposta es guarda una estona.
const DURA_SALUT: Duration = Duration::from_secs(5);
const SURT: &str = "/surt";
const GALETA: &str = "espigol_sessio";

/// El que té la web quan encara no se sap qui hi ha.
#[derive(Clone)]
struct Porteria {
    cataleg: Arc<Cataleg>,
    acces: Arc<Acces>,
}

/// El que té una pàgina quan ja se sap qui la demana. El fa `demana_sessio`.
#[derive(Clone)]
struct Estat {
    cataleg: Arc<Cataleg>,
    qui: Qui,
    falta_confirmar: bool,
}

pub async fn serveix(cataleg: Arc<Cataleg>, acces: Arc<Acces>, port: u16) -> std::io::Result<()> {
    comprova_adreca(acces.adreca()).map_err(std::io::Error::other)?;
    let oient = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
    println!("La web és a http://{}", oient.local_addr()?);
    println!("Per aturar-la, pitja Ctrl+C.");
    axum::serve(oient, rutes(cataleg, acces)).await
}

pub fn rutes(cataleg: Arc<Cataleg>, acces: Arc<Acces>) -> Router {
    let publica = nom_public(acces.adreca()).map(Arc::from);
    let porteria = Porteria { cataleg, acces };
    let amb_sessio = middleware::from_fn_with_state(porteria.clone(), demana_sessio);
    Router::new()
        .route("/", get(inici))
        .route("/operacio/{nom}", get(consulta).post(envia))
        .route_layer(amb_sessio)
        // A partir d'aquí, sense haver entrat.
        .route(SURT, post(surt))
        .route("/entra/{secret}", get(mira_enllac).post(entra))
        .route("/entra/{secret}/no", post(no_soc_jo))
        .layer(middleware::from_fn_with_state(
            porteria.clone(),
            si_no_es_tancat,
        ))
        // Ha de contestar també quan és tancat.
        .route(SALUT, get(salut))
        .layer(Extension(Salut::default()))
        .merge(crate::estatics::rutes())
        .layer(middleware::from_fn_with_state(publica, nomes_des_d_aqui))
        .with_state(porteria)
}

/// Una altra web oberta al mateix navegador no ha de poder fer peticions en nom
/// de qui té Espígol obert.
async fn nomes_des_d_aqui(
    State(publica): State<Option<Arc<str>>>,
    peticio: Request,
    seguent: Next,
) -> Response {
    if ve_d_aqui(peticio.method(), peticio.headers(), publica.as_deref()) {
        seguent.run(peticio).await
    } else {
        (StatusCode::FORBIDDEN, "Aquesta petició no ve d'Espígol.").into_response()
    }
}

/// `publica` és el nom de la web, si en té un de fora d'aquest ordinador.
fn ve_d_aqui(metode: &Method, capcaleres: &HeaderMap, publica: Option<&str>) -> bool {
    let text = |nom| capcaleres.get(nom).and_then(|v| v.to_str().ok());
    let Some(amfitrio) = text(header::HOST) else {
        return false;
    };
    let esquema = if es_local(amfitrio) {
        "http://"
    } else if publica.is_some_and(|nom| nom.eq_ignore_ascii_case(amfitrio)) {
        "https://"
    } else {
        return false;
    };
    match text(header::ORIGIN) {
        Some(origen) => origen
            .strip_prefix(esquema)
            .is_some_and(|nom| nom.eq_ignore_ascii_case(amfitrio)),
        None => metode == Method::GET || metode == Method::HEAD,
    }
}

/// Si un nom, amb port o sense, és d'aquest mateix ordinador.
fn es_local(amfitrio: &str) -> bool {
    let nom = amfitrio.rsplit_once(':').map_or(amfitrio, |(nom, _)| nom);
    matches!(nom, "127.0.0.1" | "localhost")
}

/// El nom i el port d'una adreça que no és d'aquest ordinador.
fn nom_public(adreca: &str) -> Option<&str> {
    adreca.strip_prefix("https://").filter(|nom| !es_local(nom))
}

/// Una adreça pública ha d'anar per HTTPS, i no pot dur res darrere el nom: els
/// navegadors no ho enviarien, i la web rebutjaria tothom.
fn comprova_adreca(adreca: &str) -> Result<(), Error> {
    if adreca.strip_prefix("http://").is_some_and(es_local) {
        return Ok(());
    }
    let Some(nom) = adreca.strip_prefix("https://") else {
        return Err(Error::Regla(format!(
            "l'adreça {adreca} ha de començar per https://"
        )));
    };
    let bo = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':');
    if nom.is_empty() || !nom.chars().all(bo) {
        return Err(Error::Regla(format!(
            "l'adreça {adreca} només pot dur el nom de la web i el port"
        )));
    }
    Ok(())
}

/// La darrera resposta de `/salut`, i quan es va mirar.
#[derive(Clone, Default)]
struct Salut(Arc<Mutex<Option<(Instant, StatusCode, String)>>>);

/// Diu si el programa pot llegir les dades, i quina versió és.
async fn salut(State(porteria): State<Porteria>, Extension(salut): Extension<Salut>) -> Response {
    // Qui arriba mentre es mira espera, i aprofita la mateixa resposta.
    let mut darrera = salut.0.lock().await;
    let (codi, text) = match &*darrera {
        Some((quan, codi, text)) if quan.elapsed() < DURA_SALUT => (*codi, text.clone()),
        _ => {
            let cataleg = porteria.cataleg;
            let vist = tokio::task::spawn_blocking(move || cataleg.salut())
                .await
                .unwrap_or_else(|e| Err(Error::Intern(e.to_string())));
            let (codi, text) = match vist {
                Ok(false) => (StatusCode::OK, VERSIO_DEL_PROGRAMA.to_owned()),
                Ok(true) => (StatusCode::OK, format!("{VERSIO_DEL_PROGRAMA} tancat")),
                Err(e) => {
                    eprintln!("no puc llegir les dades: {e}");
                    (StatusCode::SERVICE_UNAVAILABLE, "malament".to_owned())
                }
            };
            *darrera = Some((Instant::now(), codi, text.clone()));
            (codi, text)
        }
    };
    (codi, [(header::CACHE_CONTROL, "no-store")], text).into_response()
}

/// Crida `Acces` en un fil a part, com es fa amb el catàleg.
async fn a_la_porteria<T: Send + 'static>(
    porteria: &Porteria,
    feina: impl FnOnce(&Acces) -> Result<T, Error> + Send + 'static,
) -> Result<T, Error> {
    let acces = porteria.acces.clone();
    tokio::task::spawn_blocking(move || feina(&acces))
        .await
        .map_err(|e| Error::Intern(e.to_string()))?
}

/// Mentre es repassa una còpia recuperada no hi pot entrar ningú. Es mira a cada
/// petició: la web podria estar engegada d'abans.
async fn si_no_es_tancat(
    State(porteria): State<Porteria>,
    peticio: Request,
    seguent: Next,
) -> Response {
    match a_la_porteria(&porteria, Acces::tancat).await {
        Ok(false) => seguent.run(peticio).await,
        Ok(true) => pinta(
            StatusCode::SERVICE_UNAVAILABLE,
            &Entrada {
                titol: TANCAT,
                text: "Torna-ho a provar d'aquí a una estona.",
                entra: None,
            },
        ),
        Err(e) => pagina_d_error(&e),
    }
}

/// Mira de qui és la sessió, i només deixa passar qui toca.
async fn demana_sessio(
    State(porteria): State<Porteria>,
    mut peticio: Request,
    seguent: Next,
) -> Response {
    let identitat = match sessio(peticio.headers()) {
        None => Ok(Identitat::Ningu),
        Some(secret) => a_la_porteria(&porteria, move |a| a.qui_es(&secret)).await,
    };
    let (qui, falta_confirmar) = match identitat {
        Err(e) => return pagina_d_error(&e),
        Ok(Identitat::Ningu) => return no_ha_entrat(),
        Ok(Identitat::FaltaConfirmar(qui)) => (qui, true),
        Ok(Identitat::Dins(qui)) => (qui, false),
    };
    if falta_confirmar && peticio.uri().path() != LES_MEVES_DADES {
        return Redirect::to(LES_MEVES_DADES).into_response();
    }
    peticio.extensions_mut().insert(Estat {
        cataleg: porteria.cataleg,
        qui,
        falta_confirmar,
    });
    seguent.run(peticio).await
}

/// El secret de la sessió, si el navegador en duu cap.
fn sessio(capcaleres: &HeaderMap) -> Option<String> {
    capcaleres
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|galeta| galeta.trim().split_once('='))
        .find(|(nom, _)| *nom == GALETA)
        .map(|(_, valor)| valor.to_owned())
}

fn galeta(acces: &Acces, secret: &str, segons: i64) -> String {
    let segura = if acces.es_https() { "; Secure" } else { "" };
    format!("{GALETA}={secret}; Path=/; Max-Age={segons}; HttpOnly; SameSite=Lax{segura}")
}

fn no_ha_entrat() -> Response {
    pinta(
        StatusCode::UNAUTHORIZED,
        &Entrada {
            titol: "Aquest aparell no està connectat a Espígol",
            text: "Escriu «entrar» al WhatsApp d'Espígol, i t'enviarà un enllaç.",
            entra: None,
        },
    )
}

/// Obrir l'enllaç no el gasta: només ensenya un botó amb l'àlies. Hi ha
/// programes que obren els enllaços tots sols per mirar-los.
async fn mira_enllac(State(porteria): State<Porteria>, Path(secret): Path<String>) -> Response {
    let no = format!("/entra/{secret}/no");
    let resposta = match a_la_porteria(&porteria, move |a| a.obre_enllac(&secret)).await {
        Ok(Some(alies)) => pinta(
            StatusCode::OK,
            &Entrada {
                titol: "Entra a Espígol",
                text: "",
                entra: Some((alies, no)),
            },
        ),
        Ok(None) => enllac_que_no_val(),
        Err(e) => pagina_d_error(&e),
    };
    sense_dir_d_on_ve(resposta)
}

async fn entra(State(porteria): State<Porteria>, Path(secret): Path<String>) -> Response {
    let resposta = match a_la_porteria(&porteria, move |a| a.entra(&secret)).await {
        Ok(Some(nova)) => {
            let galeta = galeta(&porteria.acces, &nova, porteria.acces.dura_sessio());
            ([(header::SET_COOKIE, galeta)], Redirect::to("/")).into_response()
        }
        Ok(None) => enllac_que_no_val(),
        Err(e) => pagina_d_error(&e),
    };
    sense_dir_d_on_ve(resposta)
}

/// Qui ha obert l'enllaç diu que no és aquell soci: l'enllaç es gasta, i així
/// no hi entra ningú.
async fn no_soc_jo(State(porteria): State<Porteria>, Path(secret): Path<String>) -> Response {
    let resposta = match a_la_porteria(&porteria, move |a| a.rebutja(&secret)).await {
        Ok(true) => pinta(
            StatusCode::OK,
            &Entrada {
                titol: "No hi has entrat",
                text: "Aquest enllaç era d'un altre soci, i ja no serveix. Avisa la cooperativa: hi deu haver un error a les fitxes.",
                entra: None,
            },
        ),
        Ok(false) => enllac_que_no_val(),
        Err(e) => pagina_d_error(&e),
    };
    sense_dir_d_on_ve(resposta)
}

fn enllac_que_no_val() -> Response {
    pinta(
        StatusCode::GONE,
        &Entrada {
            titol: "Aquest enllaç ja no val",
            text: "Per tenir-ne un de nou, escriu «entrar» al WhatsApp d'Espígol.",
            entra: None,
        },
    )
}

/// L'adreça duu el secret, i no s'ha de dir a cap altra web. No pot ser
/// `no-referrer`: el navegador enviaria `Origin: null` i el botó no aniria.
fn sense_dir_d_on_ve(mut resposta: Response) -> Response {
    resposta.headers_mut().insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("same-origin"),
    );
    resposta
}

async fn surt(State(porteria): State<Porteria>, capcaleres: HeaderMap) -> Response {
    if let Some(secret) = sessio(&capcaleres)
        && let Err(e) = a_la_porteria(&porteria, move |a| a.surt(&secret)).await
    {
        return pagina_d_error(&e);
    }
    let buida = galeta(&porteria.acces, "", 0);
    ([(header::SET_COOKIE, buida)], Redirect::to("/")).into_response()
}

async fn inici(Extension(estat): Extension<Estat>) -> Response {
    let operacions = estat
        .cataleg
        .definicions_per_a(&estat.qui)
        // L'assaig és dins la pàgina de les còpies.
        .filter(|d| te_pagina(d.nom) && d.nom != ASSAIG)
        .collect();
    let avisos = match avisos_de_copies(&estat).await {
        Ok(avisos) => avisos,
        Err(e) => return pagina_d_error(&e),
    };
    let nifs = match nifs_canviats(&estat).await {
        Ok(nifs) => nifs,
        Err(e) => return pagina_d_error(&e),
    };
    let pagina = Inici {
        operacions,
        alies: estat.qui.nom(),
        nifs,
        avisos,
        surt: SURT,
    };
    pinta(StatusCode::OK, &pagina)
}

/// El que s'ha d'avisar de les còpies, si qui ho mira en pot saber res.
async fn avisos_de_copies(estat: &Estat) -> Result<Vec<String>, Error> {
    if !estat.cataleg.definicio(COPIES)?.deixa(&estat.qui) {
        return Ok(Vec::new());
    }
    let copies = crida(estat, COPIES, json!({}), Mode::Simula).await?;
    let avisos = copies.dades["avisos"].as_array().into_iter().flatten();
    Ok(avisos
        .filter_map(|a| a.as_str().map(str::to_owned))
        .collect())
}

/// Els socis que fa poc que s'han canviat el NIF: el número, l'àlies i quan.
/// Només surt a qui pot veure la llista de socis.
async fn nifs_canviats(estat: &Estat) -> Result<Vec<(String, String, String)>, Error> {
    if !estat.cataleg.definicio("soci.llista")?.deixa(&estat.qui) {
        return Ok(Vec::new());
    }
    let llista = crida(estat, "soci.llista", json!({}), Mode::Simula).await?;
    let socis = llista.dades["socis"].as_array();
    Ok(socis
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let quan = s["nif_canviat"].as_str()?;
            let alies = s["alies"].as_str()?;
            Some((s["soci"].to_string(), alies.to_owned(), quan.to_owned()))
        })
        .collect())
}

/// Ensenya el formulari. Si l'operació només consulta i ja hi ha dades a
/// l'adreça, també el resultat: així es pot guardar com a enllaç.
async fn consulta(
    Extension(estat): Extension<Estat>,
    Path(nom): Path<String>,
    Query(mut valors): Query<Valors>,
) -> Response {
    let definicio = match definicio(&estat, &nom) {
        Ok(d) => d,
        Err(e) => return pagina_d_error(&e),
    };
    // Una dada personal no ha d'anar mai a una adreça: queden desades pertot.
    valors.retain(|nom, _| !definicio.camps.iter().any(|c| c.nom == *nom && c.personal));
    if pagina(definicio.nom) == Some(Pagina::Copies) {
        return copies(&estat, None).await;
    }
    if pagina(definicio.nom) == Some(Pagina::Registre) {
        return registre(&estat, definicio, &valors).await;
    }
    if pagina(definicio.nom) == Some(Pagina::Fitxa) {
        // Aquí, de l'adreça només interessa de qui és la fitxa.
        valors.retain(|nom, _| nom == SOCI || nom == DES_DE);
        if valors.contains_key(SOCI)
            && let Err(e) = emplena(&estat, "soci.mostra", &mut valors).await
        {
            return pagina_d_error(&e);
        }
    }
    if pagina(definicio.nom) == Some(Pagina::MevesDades) {
        valors.clear();
        if let Err(e) = emplena(&estat, "dades.mostra", &mut valors).await {
            return pagina_d_error(&e);
        }
    }
    let hi_ha_dades = !valors.is_empty() || definicio.camps.is_empty();
    let resultat = if definicio.escriu || !hi_ha_dades {
        None
    } else {
        Some(demana(&estat, definicio, &valors, Mode::Simula).await)
    };
    formulari(&estat, definicio, &valors, resultat).await
}

/// Simula un canvi, o el desa si ja s'ha confirmat.
async fn envia(
    Extension(estat): Extension<Estat>,
    Path(nom): Path<String>,
    Form(valors): Form<Valors>,
) -> Response {
    let definicio = match definicio(&estat, &nom) {
        Ok(d) => d,
        Err(e) => return pagina_d_error(&e),
    };
    if definicio.nom == ASSAIG {
        let resultat = demana(&estat, definicio, &valors, Mode::Desa).await;
        return copies(&estat, Some(resultat)).await;
    }
    // Sense haver carregat la fitxa, un camp en blanc esborraria la dada.
    let pagina = pagina(definicio.nom);
    let amb_versio = [Pagina::Fitxa, Pagina::MevesDades].map(Some);
    if amb_versio.contains(&pagina) && !te_valor(&valors, VERSIO) {
        let text = if pagina == Some(Pagina::Fitxa) {
            "primer has de triar el soci"
        } else {
            "torna a obrir «Les meves dades» i repassa-les"
        };
        return pagina_d_error(&Error::Regla(text.into()));
    }
    let directe = pagina == Some(Pagina::MevesDades);
    let mode = if directe || valors.contains_key(CONFIRMA) {
        Mode::Desa
    } else {
        Mode::Simula
    };
    let resultat = demana(&estat, definicio, &valors, mode).await;
    formulari(&estat, definicio, &valors, Some(resultat)).await
}

fn pagina(nom: &str) -> Option<Pagina> {
    PAGINES.iter().find(|(n, _)| *n == nom).map(|(_, p)| *p)
}

fn te_pagina(nom: &str) -> bool {
    pagina(nom).is_some()
}

fn te_valor(valors: &Valors, nom: &str) -> bool {
    valors.get(nom).is_some_and(|v| !v.trim().is_empty())
}

/// Posa al formulari una fitxa: la del soci triat, o la de qui la mira.
async fn emplena(estat: &Estat, mostra: &'static str, valors: &mut Valors) -> Result<(), Error> {
    let mostra = estat.cataleg.definicio(mostra)?;
    let fitxa = demana(estat, mostra, valors, Mode::Simula).await?;
    for (nom, valor) in fitxa.dades.as_object().into_iter().flatten() {
        let text = match valor {
            Value::String(text) => text.clone(),
            Value::Number(numero) => numero.to_string(),
            // Els rols: una llista, que s'escriu separada per comes.
            Value::Array(llista) => {
                let textos: Vec<_> = llista.iter().filter_map(Value::as_str).collect();
                textos.join(", ")
            }
            _ => continue,
        };
        valors.insert(nom.clone(), text);
    }
    Ok(())
}

fn definicio<'a>(estat: &'a Estat, nom: &str) -> Result<&'a Definicio, Error> {
    let definicio = estat.cataleg.definicio(nom)?;
    if te_pagina(nom) {
        Ok(definicio)
    } else {
        Err(Error::OperacioDesconeguda(nom.to_owned()))
    }
}

async fn demana(
    estat: &Estat,
    definicio: &Definicio,
    valors: &Valors,
    mode: Mode,
) -> Result<Resposta, Error> {
    let entrada = Camp::entrada(&definicio.camps, |nom| valors.get(nom).map(String::as_str))?;
    crida(estat, definicio.nom, entrada, mode).await
}

/// Crida el catàleg en un fil a part, perquè desar no aturi les altres pàgines.
async fn crida(
    estat: &Estat,
    nom: &'static str,
    entrada: Value,
    mode: Mode,
) -> Result<Resposta, Error> {
    let estat = estat.clone();
    tokio::task::spawn_blocking(move || {
        estat
            .cataleg
            .executa(&estat.qui, Porta::Web, nom, entrada, mode)
    })
    .await
    .map_err(|e| Error::Intern(e.to_string()))?
}

/// El que es pot triar en un camp, si no és lliure. Els anys i els socis també
/// es demanen al catàleg, com tota la resta.
async fn opcions(estat: &Estat, tipus: TipusCamp) -> Result<Option<Vec<Opcio>>, Error> {
    let opcio = |valor: String, text: String| Opcio { valor, text };
    Ok(Some(match tipus {
        TipusCamp::AnyObert => {
            let resposta = crida(estat, "any.llista", json!({}), Mode::Simula).await?;
            let anys = resposta.dades["anys"].as_array();
            anys.into_iter()
                .flatten()
                .map(|any| opcio(any.to_string(), any.to_string()))
                .collect()
        }
        TipusCamp::Soci => {
            let resposta = crida(estat, "soci.llista", json!({}), Mode::Simula).await?;
            let socis = resposta.dades["socis"].as_array();
            socis
                .into_iter()
                .flatten()
                .map(|s| {
                    let numero = s["soci"].to_string();
                    let alies = s["alies"].as_str().unwrap_or_default();
                    let text = format!("#{numero} · {alies}");
                    opcio(numero, text)
                })
                .collect()
        }
        TipusCamp::TipusSoci => TipusSoci::TOTS
            .iter()
            .map(|t| opcio(t.codi().into(), t.titol().into()))
            .collect(),
        _ => return Ok(None),
    }))
}

async fn formulari(
    estat: &Estat,
    definicio: &Definicio,
    valors: &Valors,
    resultat: Option<Result<Resposta, Error>>,
) -> Response {
    let es_fitxa = pagina(definicio.nom) == Some(Pagina::Fitxa);
    let tria_soci = es_fitxa && !te_valor(valors, VERSIO);
    let mut camps = Vec::new();
    for camp in &definicio.camps {
        let opcions = match opcions(estat, camp.tipus).await {
            Ok(opcions) => opcions,
            Err(e) => return pagina_d_error(&e),
        };
        camps.push(CampAmbValor {
            camp,
            opcions,
            valor: valors.get(&camp.nom).map_or("", String::as_str),
            // Un cop carregada la fitxa, el soci ja no es pot canviar: s'hi
            // desarien les dades d'un altre.
            amagat: camp.nom == VERSIO || (es_fitxa && camp.nom == SOCI && !tria_soci),
            desactivat: tria_soci && camp.nom != SOCI,
        });
    }
    let (codi, resposta, error) = match resultat {
        None => (StatusCode::OK, None, None),
        Some(Ok(r)) => (StatusCode::OK, Some(r), None),
        Some(Err(e)) => (codi(&e), None, Some(text_public(&e))),
    };
    let desat = resposta.as_ref().is_some_and(|r| r.desat);
    // Un cop hi ha el resultat, el formulari només fa nosa: es torna enrere. Si
    // encara s'ha de confirmar, es deixa per si s'hi vol canviar alguna cosa.
    let acabat = resposta.is_some() && (desat || !definicio.escriu);
    let soci = valors
        .get(SOCI)
        .and_then(|s| s.trim().parse::<u32>().ok())
        .filter(|_| definicio.camps.iter().any(|c| c.tipus == TipusCamp::Soci));
    let mostra_soci = definicio.nom == "soci.mostra" && resposta.is_some();
    let accions = match soci {
        Some(soci) if mostra_soci => accions_de_soci(estat, soci, &resposta),
        _ => Vec::new(),
    };
    let des_de = valors.get(DES_DE).filter(|nom| te_pagina(nom));
    let enrere = if let Some(nom) = des_de {
        format!("/operacio/{nom}")
    } else if let Some(soci) = soci.filter(|_| definicio.escriu) {
        format!("/operacio/soci.mostra?soci={soci}")
    } else if acabat && !definicio.escriu && !definicio.camps.is_empty() {
        format!("/operacio/{}", definicio.nom)
    } else {
        "/".to_owned()
    };
    let meves_dades = pagina(definicio.nom) == Some(Pagina::MevesDades);
    // El que té apuntat la cooperativa i el soci no es pot canviar tot sol.
    let nomes_es_mira = if meves_dades && !acabat {
        match crida(estat, "dades.mostra", json!({}), Mode::Simula).await {
            Ok(fitxa) => fitxa
                .informe
                .files
                .into_iter()
                .filter(|f| !definicio.camps.iter().any(|c| c.titol == f.concepte))
                .collect(),
            Err(e) => return pagina_d_error(&e),
        }
    } else {
        Vec::new()
    };
    let pagina = Formulari {
        definicio,
        meves_dades,
        nomes_es_mira,
        // Fins que no les confirma, no pot anar enlloc més.
        pot_tornar: desat || !estat.falta_confirmar,
        surt: SURT,
        camps,
        tria_soci,
        accions,
        desat,
        acabat,
        enrere,
        informe: resposta.map(|r| r.informe),
        error,
        confirma: CONFIRMA,
        des_de: DES_DE,
    };
    pinta(codi, &pagina)
}

/// La pàgina de les còpies. Si s'acaba d'escriure un codi, diu si era bo.
async fn copies(estat: &Estat, assaig: Option<Result<Resposta, Error>>) -> Response {
    let (definicio, assajar) = match (
        estat.cataleg.definicio(COPIES),
        estat.cataleg.definicio(ASSAIG),
    ) {
        (Ok(copies), Ok(assaig)) => (copies, assaig),
        (Err(e), _) | (_, Err(e)) => return pagina_d_error(&e),
    };
    let informe = match crida(estat, COPIES, json!({}), Mode::Simula).await {
        Ok(r) => r.informe,
        Err(e) => return pagina_d_error(&e),
    };
    let (codi, error) = match &assaig {
        Some(Err(e)) => (codi(e), Some(text_public(e))),
        _ => (StatusCode::OK, None),
    };
    let pagina = PaginaCopies {
        definicio,
        assajar,
        informe,
        desat: matches!(assaig, Some(Ok(_))),
        error,
    };
    pinta(codi, &pagina)
}

/// El registre de canvis, amb els més nous primer.
async fn registre(estat: &Estat, definicio: &Definicio, valors: &Valors) -> Response {
    let resposta = match demana(estat, definicio, valors, Mode::Simula).await {
        Ok(r) => r,
        Err(e) => return pagina_d_error(&e),
    };
    let socis = match opcions(estat, TipusCamp::Soci).await {
        Ok(socis) => socis.unwrap_or_default(),
        Err(e) => return pagina_d_error(&e),
    };
    let soci = valors.get(SOCI).map_or("", |s| s.trim());
    let pagina = PaginaRegistre {
        definicio,
        mes_antics: resposta.dades["abans_de"].as_i64(),
        linies: resposta.informe.seccions,
        enrere: if soci.is_empty() {
            "/".to_owned()
        } else {
            format!("/operacio/soci.mostra?soci={soci}")
        },
        socis,
        soci,
    };
    pinta(StatusCode::OK, &pagina)
}

/// El que es pot fer amb el soci que es mostra.
fn accions_de_soci(
    estat: &Estat,
    soci: u32,
    resposta: &Option<Resposta>,
) -> Vec<(&'static str, String)> {
    let de_baixa = resposta
        .as_ref()
        .is_some_and(|r| !r.dades["baixa"].is_null());
    let baixa = if de_baixa {
        "soci.reactiva"
    } else {
        "soci.baixa"
    };
    estat
        .cataleg
        .definicions_per_a(&estat.qui)
        .filter(|d| ["soci.canvia", "soci.rols", baixa, "registre.mostra"].contains(&d.nom))
        .map(|d| (d.titol, format!("/operacio/{}?soci={soci}", d.nom)))
        .collect()
}

fn codi(error: &Error) -> StatusCode {
    match error {
        Error::OperacioDesconeguda(_) | Error::NoTrobat(_) => StatusCode::NOT_FOUND,
        Error::SensePermis(_) => StatusCode::FORBIDDEN,
        Error::DadesIncorrectes(_)
        | Error::FaltaCamp { .. }
        | Error::MalEscrit { .. }
        | Error::Regla(_) => StatusCode::UNPROCESSABLE_ENTITY,
        Error::Intern(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

/// El detall d'una fallada interna va a la terminal, no a la pàgina.
fn text_public(error: &Error) -> String {
    if let Error::Intern(_) = error {
        eprintln!("{error}");
        return "hi ha hagut un error del programa i no s'ha desat res".to_owned();
    }
    error.clone().amb_titols().to_string()
}

fn pagina_d_error(error: &Error) -> Response {
    pinta(
        codi(error),
        &PaginaError {
            error: text_public(error),
        },
    )
}

fn pinta(codi: StatusCode, pagina: &impl Template) -> Response {
    match pagina.render() {
        // Si es desàs una còpia, «Enrere» ensenyaria dades a qui vengui després.
        Ok(html) => (codi, [(header::CACHE_CONTROL, "no-store")], Html(html)).into_response(),
        Err(e) => {
            eprintln!("no puc pintar la pàgina: {e}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

struct CampAmbValor<'a> {
    camp: &'a Camp,
    valor: &'a str,
    /// Si només es pot triar d'una llista, què hi ha.
    opcions: Option<Vec<Opcio>>,
    amagat: bool,
    desactivat: bool,
}

struct Opcio {
    valor: String,
    text: String,
}

impl CampAmbValor<'_> {
    /// Quin teclat ha d'obrir el mòbil.
    fn teclat(&self) -> &'static str {
        match self.camp.tipus {
            TipusCamp::Enter | TipusCamp::AnyObert | TipusCamp::Soci => "numeric",
            TipusCamp::Import => "decimal",
            TipusCamp::Text | TipusCamp::Data | TipusCamp::TipusSoci => "text",
        }
    }

    /// El text de l'opció que està triada.
    fn triada(&self) -> Option<&str> {
        let opcions = self.opcions.iter().flatten();
        let mut triades = opcions.filter(|o| o.valor == self.valor);
        triades.next().map(|o| o.text.as_str())
    }

    fn es_data(&self) -> bool {
        self.camp.tipus == TipusCamp::Data
    }

    fn es_any(&self) -> bool {
        self.camp.tipus == TipusCamp::AnyObert
    }
}

#[derive(Template)]
#[template(path = "inici.html")]
struct Inici<'a> {
    operacions: Vec<&'a Definicio>,
    /// De qui és la sessió.
    alies: &'a str,
    nifs: Vec<(String, String, String)>,
    /// El que s'ha de saber de les còpies de seguretat.
    avisos: Vec<String>,
    surt: &'static str,
}

/// La pàgina de qui encara no ha entrat.
#[derive(Template)]
#[template(path = "entrada.html")]
struct Entrada {
    titol: &'static str,
    text: &'static str,
    /// Si pot entrar: amb quin àlies, i on ha d'enviar que no és ell.
    entra: Option<(String, String)>,
}

#[derive(Template)]
#[template(path = "formulari.html")]
struct Formulari<'a> {
    definicio: &'a Definicio,
    meves_dades: bool,
    /// Les dades que surten però no es poden canviar aquí.
    nomes_es_mira: Vec<Fila>,
    pot_tornar: bool,
    surt: &'static str,
    camps: Vec<CampAmbValor<'a>>,
    /// Si encara falta triar de qui és la fitxa.
    tria_soci: bool,
    /// Enllaços cap al que es pot fer amb el que es mostra.
    accions: Vec<(&'static str, String)>,
    informe: Option<Informe>,
    desat: bool,
    /// Si ja no queda res per omplir.
    acabat: bool,
    enrere: String,
    error: Option<String>,
    confirma: &'static str,
    des_de: &'static str,
}

#[derive(Template)]
#[template(path = "registre.html")]
struct PaginaRegistre<'a> {
    definicio: &'a Definicio,
    socis: Vec<Opcio>,
    /// El que s'ha triat. En blanc, tots.
    soci: &'a str,
    linies: Vec<Seccio>,
    /// Si n'hi ha de més antics, des d'on s'han de demanar.
    mes_antics: Option<i64>,
    enrere: String,
}

#[derive(Template)]
#[template(path = "copies.html")]
struct PaginaCopies<'a> {
    definicio: &'a Definicio,
    /// L'operació del formulari, d'on surten el camp i els textos.
    assajar: &'a Definicio,
    informe: Informe,
    desat: bool,
    error: Option<String>,
}

#[derive(Template)]
#[template(path = "error.html")]
struct PaginaError {
    error: String,
}
