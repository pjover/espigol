//! La web: pàgines HTML fetes damunt el catàleg.
//!
//! Encara no hi ha entrada d'usuaris. Per això només escolta en aquest
//! ordinador, i qui l'engega és qui hi fa les coses, com a administrador.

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
    Camp, Cataleg, Definicio, Error, Informe, Mode, Porta, Qui, Resposta, TipusCamp, TipusSoci,
};
use serde_json::{Value, json};
use tokio::net::TcpListener;

/// Com és la pàgina d'una operació.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pagina {
    /// Un formulari fet tot sol a partir del catàleg.
    Formulari,
    /// El mateix, però s'emplena amb la fitxa del soci que s'ha triat.
    Fitxa,
}

/// La pàgina de cada operació. Una operació que no hi sigui no surt a la web, i
/// la prova `tota_operacio_te_pagina` falla.
pub const PAGINES: &[(&str, Pagina)] = &[
    ("any.obre", Pagina::Formulari),
    ("any.mostra", Pagina::Formulari),
    ("any.llista", Pagina::Formulari),
    ("soci.crea", Pagina::Formulari),
    ("soci.llista", Pagina::Formulari),
    ("soci.mostra", Pagina::Formulari),
    ("soci.canvia", Pagina::Fitxa),
    ("soci.rols", Pagina::Fitxa),
    ("soci.baixa", Pagina::Formulari),
    ("soci.reactiva", Pagina::Formulari),
];

/// El nom del botó de confirmar. El guió baix evita que sigui el d'una dada.
const CONFIRMA: &str = "_confirma";

/// De quina operació es ve, per saber on ha de tornar «Enrere».
const DES_DE: &str = "_des_de";

/// Els camps que la pàgina d'una fitxa tracta a part.
const SOCI: &str = "soci";
const VERSIO: &str = "versio";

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
        .definicions_per_a(&estat.qui)
        .filter(|d| te_pagina(d.nom))
        .collect();
    pinta(StatusCode::OK, &Inici { operacions })
}

/// Ensenya el formulari. Si l'operació només consulta i ja hi ha dades a
/// l'adreça, també el resultat: així es pot guardar com a enllaç.
async fn consulta(
    State(estat): State<Estat>,
    Path(nom): Path<String>,
    Query(mut valors): Query<Valors>,
) -> Response {
    let definicio = match definicio(&estat, &nom) {
        Ok(d) => d,
        Err(e) => return pagina_d_error(&e),
    };
    // Una dada personal no ha d'anar mai a una adreça: queden desades pertot.
    valors.retain(|nom, _| !definicio.camps.iter().any(|c| c.nom == *nom && c.personal));
    if pagina(definicio.nom) == Some(Pagina::Fitxa) {
        // Aquí, de l'adreça només interessa de qui és la fitxa.
        valors.retain(|nom, _| nom == SOCI || nom == DES_DE);
        if valors.contains_key(SOCI)
            && let Err(e) = emplena(&estat, &mut valors).await
        {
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
    State(estat): State<Estat>,
    Path(nom): Path<String>,
    Form(valors): Form<Valors>,
) -> Response {
    let definicio = match definicio(&estat, &nom) {
        Ok(d) => d,
        Err(e) => return pagina_d_error(&e),
    };
    // Sense haver carregat la fitxa, un camp en blanc esborraria la dada.
    if pagina(definicio.nom) == Some(Pagina::Fitxa) && !te_valor(&valors, VERSIO) {
        return pagina_d_error(&Error::Regla("primer has de triar el soci".into()));
    }
    let mode = if valors.contains_key(CONFIRMA) {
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

/// Posa al formulari les dades del soci triat.
async fn emplena(estat: &Estat, valors: &mut Valors) -> Result<(), Error> {
    let mostra = estat.cataleg.definicio("soci.mostra")?;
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
                    let text = format!("{numero} · {alies}");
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
            amagat: es_fitxa && (camp.nom == VERSIO || (camp.nom == SOCI && !tria_soci)),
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
    let pagina = Formulari {
        definicio,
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
        .filter(|d| ["soci.canvia", "soci.rols", baixa].contains(&d.nom))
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
}

#[derive(Template)]
#[template(path = "formulari.html")]
struct Formulari<'a> {
    definicio: &'a Definicio,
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
#[template(path = "error.html")]
struct PaginaError {
    error: String,
}
