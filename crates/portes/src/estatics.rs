//! Els fitxers que no canvien: l'estil, la lletra, el logo i les icones. Van dins el
//! programa, i així no s'han de copiar a part ni demanar a cap altra web.

use axum::Router;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::routing::get;

macro_rules! logo {
    ($nom:literal) => {
        include_bytes!(concat!("../../../recursos/logo/", $nom))
    };
}

macro_rules! lletra {
    ($nom:literal) => {
        include_bytes!(concat!("../../../recursos/lletra/", $nom))
    };
}

const MANIFEST: &str = r##"{
  "name": "Espígol",
  "lang": "ca",
  "start_url": "/",
  "display": "standalone",
  "background_color": "#ffffff",
  "theme_color": "#8a5fb0",
  "icons": [
    {"src": "/estatics/icona-192.png", "sizes": "192x192", "type": "image/png"},
    {"src": "/estatics/icona-512.png", "sizes": "512x512", "type": "image/png"}
  ]
}"##;

const SVG: &str = "image/svg+xml";
const PNG: &str = "image/png";
const TTF: &str = "font/ttf";

const FITXERS: &[(&str, &str, &[u8])] = &[
    (
        "/estatics/estil.css",
        "text/css; charset=utf-8",
        include_bytes!("../estatics/estil.css"),
    ),
    (
        "/estatics/web.webmanifest",
        "application/manifest+json",
        MANIFEST.as_bytes(),
    ),
    ("/estatics/logo-blanc.svg", SVG, logo!("logo-blanc.svg")),
    ("/estatics/pestanya.svg", SVG, logo!("pestanya.svg")),
    ("/estatics/icona-180.png", PNG, logo!("icona-180.png")),
    ("/estatics/icona-192.png", PNG, logo!("icona-192.png")),
    ("/estatics/icona-512.png", PNG, logo!("icona-512.png")),
    (
        "/estatics/AlegreyaSans-Regular.ttf",
        TTF,
        lletra!("AlegreyaSans-Regular.ttf"),
    ),
    (
        "/estatics/AlegreyaSans-Bold.ttf",
        TTF,
        lletra!("AlegreyaSans-Bold.ttf"),
    ),
];

pub(crate) fn rutes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    FITXERS
        .iter()
        .fold(Router::new(), |rutes, &(adreca, tipus, cos)| {
            // La lletra pesa i no canvia: el navegador se la guarda una setmana.
            let guarda = if tipus == TTF {
                "max-age=604800"
            } else {
                "no-cache"
            };
            rutes.route(
                adreca,
                get(move || async move { ([(CONTENT_TYPE, tipus), (CACHE_CONTROL, guarda)], cos) }),
            )
        })
}
