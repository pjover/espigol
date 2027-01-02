use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    OperacioDesconeguda(String),
    SensePermis(String),
    DadesIncorrectes(String),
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
            Self::Intern(m) => write!(f, "error intern: {m}"),
        }
    }
}

impl std::error::Error for Error {}
