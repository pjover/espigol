use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    OperacioDesconeguda(String),
    SensePermis(String),
    DadesIncorrectes(String),
    /// Falta una dada obligatòria. `nom` és el del codi i `titol`, el que es
    /// llegeix a la web.
    FaltaCamp {
        nom: String,
        titol: String,
    },
    /// Una dada que no s'entén. `com` diu com s'ha d'escriure, i mai el que
    /// s'havia escrit: podria ser una dada personal.
    MalEscrit {
        nom: String,
        titol: String,
        com: String,
    },
    NoTrobat(String),
    /// La petició està ben escrita, però una regla no la deixa fer.
    Regla(String),
    /// Una fallada del programa o de la màquina, no de qui ho demana.
    Intern(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OperacioDesconeguda(nom) => write!(f, "l'operació «{nom}» no existeix"),
            Self::SensePermis(m)
            | Self::DadesIncorrectes(m)
            | Self::NoTrobat(m)
            | Self::Regla(m) => f.write_str(m),
            Self::FaltaCamp { nom, .. } => write!(f, "falta «{nom}»"),
            Self::MalEscrit { nom, com, .. } => write!(f, "«{nom}» no està ben escrit: {com}"),
            Self::Intern(m) => write!(f, "error intern: {m}"),
        }
    }
}

impl std::error::Error for Error {}

impl Error {
    /// El que es contesta a qui fa servir la terminal sense dir qui és.
    pub(crate) fn falta_persona() -> Self {
        Self::SensePermis(
            "falta dir qui ets: posa --persona amb el teu número de soci o el teu àlies, o la variable ESPIGOL_PERSONA. Si encara no hi ha cap soci, fes la primera fitxa amb «espigol soci crea»".into(),
        )
    }

    /// El mateix error, amb els camps dits pel seu títol i no pel nom del codi.
    pub fn amb_titols(self) -> Self {
        match self {
            Self::FaltaCamp { titol, .. } => Self::FaltaCamp {
                nom: titol.clone(),
                titol,
            },
            Self::MalEscrit { titol, com, .. } => Self::MalEscrit {
                nom: titol.clone(),
                titol,
                com,
            },
            altre => altre,
        }
    }
}
