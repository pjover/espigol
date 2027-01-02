#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rol {
    SociProductor,
    Administrador,
}

/// Qui demana l'operació.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Qui {
    Persona {
        nom: String,
        rols: Vec<Rol>,
    },
    /// Un agent d'IA. Pot consultar i simular, però no desa mai res.
    Agent,
}

impl Qui {
    pub fn nom(&self) -> &str {
        match self {
            Self::Persona { nom, .. } => nom,
            Self::Agent => "agent",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Porta {
    Cli,
    Web,
    Mcp,
}

impl Porta {
    pub fn nom(self) -> &'static str {
        match self {
            Self::Cli => "cli",
            Self::Web => "web",
            Self::Mcp => "mcp",
        }
    }
}

/// El que una operació sap de qui la demana.
#[derive(Clone, Copy, Debug)]
pub struct Context<'a> {
    pub qui: &'a Qui,
    pub porta: Porta,
    /// Segons des de l'1 de gener de 1970, en hora universal.
    pub ara: i64,
}

/// Quines persones poden fer una operació. Els agents van a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permis {
    Tothom,
    Nomes(&'static [Rol]),
}

impl Permis {
    pub fn deixa(self, rols: &[Rol]) -> bool {
        match self {
            Self::Tothom => true,
            Self::Nomes(permesos) => rols.iter().any(|rol| permesos.contains(rol)),
        }
    }
}
