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
    NoEsEnter {
        nom: String,
        titol: String,
        text: String,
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
            Self::NoEsEnter { nom, text, .. } => write!(
                f,
                "«{nom}» ha de ser un nombre enter, i has escrit «{text}»"
            ),
            Self::Intern(m) => write!(f, "error intern: {m}"),
        }
    }
}

impl std::error::Error for Error {}

impl Error {
    /// El mateix error, amb els camps dits pel seu títol i no pel nom del codi.
    pub fn amb_titols(self) -> Self {
        match self {
            Self::FaltaCamp { titol, .. } => Self::FaltaCamp {
                nom: titol.clone(),
                titol,
            },
            Self::NoEsEnter { titol, text, .. } => Self::NoEsEnter {
                nom: titol.clone(),
                titol,
                text,
            },
            altre => altre,
        }
    }
}
