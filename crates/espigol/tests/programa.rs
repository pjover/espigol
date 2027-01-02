//! El programa de veres, de punta a punta: amb el seu fitxer de dades i les
//! tres portes.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};

use serde_json::{Value, json};

/// Una carpeta que s'esborra quan acaba la prova.
struct Carpeta(PathBuf);

impl Carpeta {
    fn nova(nom: &str) -> Self {
        let ruta =
            Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{nom}-{}", std::process::id()));
        std::fs::create_dir_all(&ruta).unwrap();
        Self(ruta)
    }

    /// Amb una sòcia inventada, que fa la feina a les proves.
    fn amb_aina(nom: &str) -> Self {
        let carpeta = Self::nova(nom);
        let sortida = carpeta.executa(&AINA);
        assert!(sortida.status.success(), "{}", text(&sortida.stderr));
        carpeta
    }

    fn dades(&self) -> PathBuf {
        self.0.join("prova.db")
    }

    fn espigol(&self, arguments: &[&str]) -> Command {
        let mut ordre = Command::new(env!("CARGO_BIN_EXE_espigol"));
        ordre
            .args(arguments)
            .env("ESPIGOL_DADES", self.dades())
            .env("ESPIGOL_PERSONA", "Aina");
        ordre
    }

    fn executa(&self, arguments: &[&str]) -> Output {
        self.espigol(arguments).output().unwrap()
    }
}

impl Drop for Carpeta {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Un programa engegat, que s'atura quan acaba la prova encara que falli.
struct Engegat(Child);

impl Drop for Engegat {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

const AINA: [&str; 13] = [
    "soci",
    "crea",
    "--nom",
    "Aina",
    "--llinatges",
    "Inventada",
    "--alies",
    "Aina",
    "--tipus",
    "productor",
    "--alta",
    "2020-01-31",
    "--confirma",
];

const OBRE: [&str; 8] = [
    "any",
    "obre",
    "--any",
    "2027",
    "--corrent",
    "1234,56",
    "--inversio",
    "2000",
];

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn un_any_obert_per_la_cli_es_veu_igual_a_la_web_i_al_mcp() {
    let carpeta = Carpeta::amb_aina("portes");

    let simulat = carpeta.executa(&OBRE);
    assert!(simulat.status.success(), "{}", text(&simulat.stderr));
    assert!(text(&simulat.stdout).contains("no s'ha desat res"));
    assert!(
        !carpeta
            .executa(&["any", "mostra", "--any", "2027"])
            .status
            .success()
    );

    let desat = carpeta.executa(&[&OBRE[..], &["--confirma"]].concat());
    assert!(
        text(&desat.stdout).contains("Desat."),
        "{}",
        text(&desat.stderr)
    );

    let cli = text(&carpeta.executa(&["any", "mostra", "--any", "2027"]).stdout);
    for import in ["1.234,56 €", "2.000,00 €"] {
        assert!(cli.contains(import), "CLI: {cli}");
    }

    let html = per_la_web(&carpeta, "/operacio/any.mostra?any=2027");
    for import in ["1.234,56 €", "2.000,00 €"] {
        assert!(html.contains(import), "web: {html}");
    }

    let [eines, vist, simulat] = pel_mcp(&carpeta);
    let noms: Vec<_> = eines["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|eina| eina["name"].as_str().unwrap())
        .collect();
    assert_eq!(noms, ["any_obre", "any_mostra", "any_llista"]);
    assert_eq!(
        vist["result"]["structuredContent"]["limits"],
        json!({"corrent": "1234.56", "inversio": "2000.00"})
    );
    assert_eq!(vist["result"]["content"][0]["text"], cli);
    assert_ne!(simulat["result"]["isError"], true, "{simulat}");
    assert!(
        !carpeta
            .executa(&["any", "mostra", "--any", "2028"])
            .status
            .success(),
        "el MCP no ha de desar l'any que ha simulat"
    );

    let db = rusqlite::Connection::open(carpeta.dades()).unwrap();
    let registre: (i64, String, String) = db
        .query_row(
            "SELECT count(*), qui, porta FROM registre WHERE operacio = 'any.obre'",
            [],
            |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)),
        )
        .unwrap();
    assert_eq!(registre, (1, "Aina".into(), "cli".into()));
}

#[test]
fn llista_els_anys_del_mes_nou_al_mes_vell() {
    let carpeta = Carpeta::amb_aina("llista");
    for any in ["2027", "2029", "2028"] {
        let mut ordre = OBRE;
        ordre[3] = any;
        carpeta.executa(&[&ordre[..], &["--confirma"]].concat());
    }
    let llista = text(&carpeta.executa(&["any", "llista"]).stdout);
    let posicio = |any| llista.find(any).unwrap_or_else(|| panic!("{llista}"));
    assert!(posicio("2029") < posicio("2028") && posicio("2028") < posicio("2027"));
}

#[test]
fn s_ha_de_dir_qui_ets() {
    let carpeta = Carpeta::nova("persona");
    let sortida = carpeta
        .espigol(&OBRE)
        .env_remove("ESPIGOL_PERSONA")
        .output()
        .unwrap();
    assert!(!sortida.status.success());
    assert!(text(&sortida.stderr).contains("--persona"));
}

#[test]
fn si_dos_obren_el_mateix_any_alhora_nomes_en_guanya_un() {
    let carpeta = Carpeta::amb_aina("alhora");
    carpeta.executa(&["any", "mostra", "--any", "2027"]);
    let ordre = [&OBRE[..], &["--confirma"]].concat();
    let fills: Vec<Child> = (0..8)
        .map(|_| {
            carpeta
                .espigol(&ordre)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    let sortides: Vec<Output> = fills
        .into_iter()
        .map(|f| f.wait_with_output().unwrap())
        .collect();
    assert_eq!(sortides.iter().filter(|s| s.status.success()).count(), 1);
    for s in sortides.iter().filter(|s| !s.status.success()) {
        assert!(
            text(&s.stderr).contains("ja està obert"),
            "{}",
            text(&s.stderr)
        );
    }
}

#[test]
fn unes_dades_rompudes_no_es_donen_per_bones() {
    let carpeta = Carpeta::amb_aina("rompudes");
    carpeta.executa(&[&OBRE[..], &["--confirma"]].concat());
    let db = rusqlite::Connection::open(carpeta.dades()).unwrap();
    db.execute(
        "UPDATE anys SET document = replace(document, '1234.56', '-1.00')",
        [],
    )
    .unwrap();
    let sortida = carpeta.executa(&["any", "mostra", "--any", "2027"]);
    assert!(!sortida.status.success());
    assert!(text(&sortida.stderr).contains("no pot ser negatiu"));
}

#[test]
fn el_primer_soci_es_fa_des_de_la_terminal_i_despres_s_ha_de_dir_qui_ets() {
    let carpeta = Carpeta::nova("primer");
    let sense_persona = |arguments: &[&str]| {
        let mut ordre = carpeta.espigol(arguments);
        ordre.env_remove("ESPIGOL_PERSONA").output().unwrap()
    };
    let enllac = sense_persona(&["acces", "enllac", "--soci", "1"]);
    assert!(text(&enllac.stderr).contains("--persona"));

    let primer = sense_persona(&AINA);
    assert!(
        text(&primer.stdout).contains("Administrador"),
        "{}",
        text(&primer.stderr)
    );
    let mut biel = AINA;
    biel[7] = "Biel";
    assert!(text(&sense_persona(&biel).stderr).contains("--persona"));
    assert!(carpeta.executa(&biel).status.success());

    // Buidar una dada també s'ha de poder fer des d'aquí.
    let canvia = |valor: &str| {
        let ordre = [
            "soci",
            "canvia",
            "--soci",
            "2",
            "--mobil",
            valor,
            "--confirma",
        ];
        assert!(carpeta.executa(&ordre).status.success());
        text(&carpeta.executa(&["soci", "mostra", "--soci", "2"]).stdout)
    };
    assert!(canvia("600111222").contains("+34600111222"));
    assert!(!canvia("").contains("600111222"));
}

/// Les fletxes de `docs/arquitectura.md`: de qui pot dependre cada crate.
#[test]
fn cada_crate_nomes_depen_de_qui_toca() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for (nom, prohibits) in [
        ("domini", &["operacions", "portes", "adaptadors"][..]),
        ("operacions", &["portes", "adaptadors"]),
        ("portes", &["adaptadors"]),
        ("adaptadors", &["portes"]),
    ] {
        let manifest = std::fs::read_to_string(crates.join(nom).join("Cargo.toml")).unwrap();
        for prohibit in prohibits {
            assert!(
                !manifest.contains(&format!("\nespigol-{prohibit}")),
                "{nom} no pot dependre de {prohibit}"
            );
        }
    }
}

fn per_la_web(carpeta: &Carpeta, adreca: &str) -> String {
    let fill = carpeta
        .espigol(&["web", "--port", "0"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut fill = Engegat(fill);
    let mut linia = String::new();
    BufReader::new(fill.0.stdout.take().unwrap())
        .read_line(&mut linia)
        .unwrap();
    let amfitrio = linia.trim().rsplit_once("http://").unwrap().1;
    let demana = |metode: &str, adreca: &str, galeta: &str, cos: &str| {
        let mut connexio = TcpStream::connect(amfitrio).unwrap();
        write!(
            connexio,
            "{metode} {adreca} HTTP/1.1\r\nHost: {amfitrio}\r\nOrigin: http://{amfitrio}\r\nCookie: {galeta}\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{cos}",
            cos.len()
        )
        .unwrap();
        let mut resposta = String::new();
        connexio.read_to_string(&mut resposta).unwrap();
        resposta
    };

    // Hi entra amb un enllaç d'emergència, i confirma les dades.
    let enllac = carpeta.executa(&["acces", "enllac", "--soci", "1"]);
    let enllac = text(&enllac.stdout);
    let (_, secret) = enllac.trim().rsplit_once("/entra/").unwrap();
    let entra = demana("POST", &format!("/entra/{secret}"), "", "");
    let (_, galeta) = entra.split_once("set-cookie: ").unwrap();
    let galeta = galeta.split(';').next().unwrap();
    let confirma = demana("POST", "/operacio/dades.canvia", galeta, "versio=1");
    assert!(confirma.contains("Desat."), "{confirma}");

    let resposta = demana("GET", adreca, galeta, "");
    assert!(resposta.starts_with("HTTP/1.1 200"), "{resposta}");
    resposta
}

/// Una versió que no entén les dades no s'ha de donar per bona.
#[test]
fn la_salut_falla_si_una_fitxa_no_es_pot_llegir() {
    for rompuda in [false, true] {
        let carpeta = Carpeta::amb_aina(&format!("salut-{rompuda}"));
        if rompuda {
            rusqlite::Connection::open(carpeta.dades())
                .unwrap()
                .execute("UPDATE socis SET nif = 'dolent'", [])
                .unwrap();
        }
        let fill = carpeta
            .espigol(&["web", "--port", "0"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut fill = Engegat(fill);
        let mut linia = String::new();
        BufReader::new(fill.0.stdout.take().unwrap())
            .read_line(&mut linia)
            .unwrap();
        let amfitrio = linia.trim().rsplit_once("http://").unwrap().1;
        let mut connexio = TcpStream::connect(amfitrio).unwrap();
        write!(
            connexio,
            "GET /salut HTTP/1.1\r\nHost: {amfitrio}\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut resposta = String::new();
        connexio.read_to_string(&mut resposta).unwrap();
        let codi = if rompuda { "503" } else { "200" };
        assert!(
            resposta.starts_with(&format!("HTTP/1.1 {codi}")),
            "{resposta}"
        );
        assert!(!resposta.contains("fitxa"), "{resposta}");
    }
}

#[test]
fn la_web_no_s_engega_amb_una_adreca_publica_dolenta() {
    let carpeta = Carpeta::amb_aina("adreca");
    for dolenta in [
        "http://espigol.example",
        "espigol.example",
        "https://",
        "https://espigol.example/web",
        "https://espigol.example?x=1",
    ] {
        let sortida = carpeta.executa(&["--adreca", dolenta, "web", "--port", "0"]);
        assert!(!sortida.status.success(), "{dolenta}");
        assert!(text(&sortida.stderr).contains("l'adreça"), "{dolenta}");
    }
}

/// Fa de client MCP: demana les eines, mostra el 2027 i simula obrir el 2028.
fn pel_mcp(carpeta: &Carpeta) -> [Value; 3] {
    let fill = carpeta
        .espigol(&["mcp"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut fill = Engegat(fill);
    let mut entrada = fill.0.stdin.take().unwrap();
    let mut sortida = BufReader::new(fill.0.stdout.take().unwrap());
    let mut demana = |id: u32, metode: &str, params: Value| -> Value {
        let peticio = json!({"jsonrpc": "2.0", "id": id, "method": metode, "params": params});
        writeln!(entrada, "{peticio}").unwrap();
        if id == 1 {
            let avis = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
            writeln!(entrada, "{avis}").unwrap();
        }
        let mut linia = String::new();
        sortida.read_line(&mut linia).unwrap();
        let resposta: Value = serde_json::from_str(&linia).unwrap();
        assert_eq!(resposta["id"], id, "{resposta}");
        resposta
    };
    let client = json!({
        "protocolVersion": "2025-06-18",
        "capabilities": {},
        "clientInfo": {"name": "prova", "version": "0"},
    });
    demana(1, "initialize", client);
    [
        demana(2, "tools/list", json!({})),
        demana(
            3,
            "tools/call",
            json!({"name": "any_mostra", "arguments": {"any": 2027}}),
        ),
        demana(
            4,
            "tools/call",
            json!({"name": "any_obre", "arguments": {"any": 2028, "corrent": "1", "inversio": "2"}}),
        ),
    ]
}
