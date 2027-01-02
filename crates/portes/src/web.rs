//! La web: pàgines HTML fetes damunt el catàleg.
//!
//! Encara no hi ha entrada d'usuaris. Per això només escolta en aquest
//! ordinador, i qui l'engega és qui hi fa les coses.

use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::sync::Arc;

use askama::Template;
use axum::Router;
use axum::extract::{Form, Path, Query, Request, State};
use axum::http::{HeaderMap, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use espigol_operacions::{
    Camp, Cataleg, Definicio, Error, Informe, Mode, Porta, Qui, Resposta, TipusCamp,
};
use serde_json::{Value, json};
use tokio::net::TcpListener;

/// Com és la pàgina d'una operació.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pagina {
    /// Un formulari fet tot sol a partir del catàleg.
    Formulari,
}

/// La pàgina de cada operació. Una operació que no hi sigui no surt a la web, i
/// la prova `tota_operacio_te_pagina` falla.
pub const PAGINES: &[(&str, Pagina)] = &[
    ("any.obre", Pagina::Formulari),
    ("any.mostra", Pagina::Formulari),
    ("any.llista", Pagina::Formulari),
];

/// El nom del botó de confirmar. El guió baix evita que sigui el d'una dada.
const CONFIRMA: &str = "_confirma";

/// De quina operació es ve, per saber on ha de tornar «Enrere».
const DES_DE: &str = "_des_de";

type Valors = HashMap<String, String>;

#[derive(Clone)]
struct Estat {
    cataleg: Arc<Cataleg>,
    qui: Qui,
}

pub async fn serveix(cataleg: Arc<Cataleg>, qui: Qui, port: u16) -> std::io::Result<()> {
    let oient = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
    println!("La web és a http://{}", oient.local_addr()?);
    println!("Per aturar-la, pitja Ctrl+C.");
    axum::serve(oient, rutes(cataleg, qui)).await
}

pub fn rutes(cataleg: Arc<Cataleg>, qui: Qui) -> Router {
    Router::new()
        .route("/", get(inici))
        .route("/operacio/{nom}", get(consulta).post(envia))
        .merge(crate::estatics::rutes())
        .layer(middleware::from_fn(nomes_des_d_aqui))
        .with_state(Estat { cataleg, qui })
}

/// Una altra web oberta al mateix navegador no ha de poder fer peticions en nom
/// de qui té Espígol obert.
async fn nomes_des_d_aqui(peticio: Request, seguent: Next) -> Response {
    if ve_d_aqui(peticio.method(), peticio.headers()) {
        seguent.run(peticio).await
    } else {
        (StatusCode::FORBIDDEN, "Aquesta petició no ve d'Espígol.").into_response()
    }
}

fn ve_d_aqui(metode: &Method, capcaleres: &HeaderMap) -> bool {
    let text = |nom| capcaleres.get(nom).and_then(|v| v.to_str().ok());
    let Some(amfitrio) = text(header::HOST) else {
        return false;
    };
    let nom = amfitrio.rsplit_once(':').map_or(amfitrio, |(nom, _)| nom);
    if !matches!(nom, "127.0.0.1" | "localhost") {
        return false;
    }
    match text(header::ORIGIN) {
        Some(origen) => origen.strip_prefix("http://") == Some(amfitrio),
        None => metode == Method::GET || metode == Method::HEAD,
    }
}

async fn inici(State(estat): State<Estat>) -> Response {
    let operacions = estat
        .cataleg
        .definicions()
        .iter()
        .filter(|d| te_pagina(d.nom) && d.permis.deixa(&estat.qui))
        .collect();
    pinta(StatusCode::OK, &Inici { operacions })
}

/// Ensenya el formulari. Si l'operació només consulta i ja hi ha dades a
/// l'adreça, també el resultat: així es pot guardar com a enllaç.
async fn consulta(
    State(estat): State<Estat>,
    Path(nom): Path<String>,
    Query(valors): Query<Valors>,
) -> Response {
    let definicio = match definicio(&estat, &nom) {
        Ok(d) => d,
        Err(e) => return pagina_d_error(&e),
    };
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
    State(estat): State<Estat>,
    Path(nom): Path<String>,
    Form(valors): Form<Valors>,
) -> Response {
    let definicio = match definicio(&estat, &nom) {
        Ok(d) => d,
        Err(e) => return pagina_d_error(&e),
    };
    let mode = if valors.contains_key(CONFIRMA) {
        Mode::Desa
    } else {
        Mode::Simula
    };
    let resultat = demana(&estat, definicio, &valors, mode).await;
    formulari(&estat, definicio, &valors, Some(resultat)).await
}

fn te_pagina(nom: &str) -> bool {
    PAGINES.iter().any(|(n, _)| *n == nom)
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

/// Els anys que es poden triar. També es demanen al catàleg, com tota la resta.
async fn anys_oberts(estat: &Estat) -> Result<Vec<String>, Error> {
    let resposta = crida(estat, "any.llista", json!({}), Mode::Simula).await?;
    let anys = resposta.dades["anys"].as_array();
    Ok(anys.into_iter().flatten().map(Value::to_string).collect())
}

async fn formulari(
    estat: &Estat,
    definicio: &Definicio,
    valors: &Valors,
    resultat: Option<Result<Resposta, Error>>,
) -> Response {
    let tria_any = |camp: &Camp| camp.tipus == TipusCamp::AnyObert;
    let anys = if definicio.camps.iter().any(tria_any) {
        match anys_oberts(estat).await {
            Ok(anys) => anys,
            Err(e) => return pagina_d_error(&e),
        }
    } else {
        Vec::new()
    };
    let camps = definicio
        .camps
        .iter()
        .map(|camp| CampAmbValor {
            camp,
            opcions: tria_any(camp).then_some(anys.as_slice()),
            valor: valors.get(&camp.nom).map_or("", String::as_str),
        })
        .collect();
    let (codi, resposta, error) = match resultat {
        None => (StatusCode::OK, None, None),
        Some(Ok(r)) => (StatusCode::OK, Some(r), None),
        Some(Err(e)) => (codi(&e), None, Some(text_public(&e))),
    };
    let desat = resposta.as_ref().is_some_and(|r| r.desat);
    // Un cop hi ha el resultat, el formulari només fa nosa: es torna enrere. Si
    // encara s'ha de confirmar, es deixa per si s'hi vol canviar alguna cosa.
    let acabat = resposta.is_some() && (desat || !definicio.escriu);
    let des_de = valors.get(DES_DE).filter(|nom| te_pagina(nom));
    let enrere = if let Some(nom) = des_de {
        format!("/operacio/{nom}")
    } else if acabat && !definicio.escriu && !definicio.camps.is_empty() {
        format!("/operacio/{}", definicio.nom)
    } else {
        "/".to_owned()
    };
    let pagina = Formulari {
        definicio,
        camps,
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

fn codi(error: &Error) -> StatusCode {
    match error {
        Error::OperacioDesconeguda(_) | Error::NoTrobat(_) => StatusCode::NOT_FOUND,
        Error::SensePermis(_) => StatusCode::FORBIDDEN,
        Error::DadesIncorrectes(_)
        | Error::FaltaCamp { .. }
        | Error::NoEsEnter { .. }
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
        Ok(html) => (codi, Html(html)).into_response(),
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
    opcions: Option<&'a [String]>,
}

impl CampAmbValor<'_> {
    /// Quin teclat ha d'obrir el mòbil.
    fn teclat(&self) -> &'static str {
        match self.camp.tipus {
            TipusCamp::Enter | TipusCamp::AnyObert => "numeric",
            TipusCamp::Import => "decimal",
            TipusCamp::Text => "text",
        }
    }
}

#[derive(Template)]
#[template(path = "inici.html")]
struct Inici<'a> {
    operacions: Vec<&'a Definicio>,
}

#[derive(Template)]
#[template(path = "formulari.html")]
struct Formulari<'a> {
    definicio: &'a Definicio,
    camps: Vec<CampAmbValor<'a>>,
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
#[template(path = "error.html")]
struct PaginaError {
    error: String,
}
