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
    /// Un agent d'IA. Pot consultar i simular, però no desa canvis de doblers.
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

/// Qui pot fer una operació.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permis {
    Tothom,
    Nomes(&'static [Rol]),
}

impl Permis {
    pub fn deixa(self, qui: &Qui) -> bool {
        match (self, qui) {
            (Self::Tothom, _) | (_, Qui::Agent) => true,
            (Self::Nomes(permesos), Qui::Persona { rols, .. }) => {
                rols.iter().any(|rol| permesos.contains(rol))
            }
        }
    }
}
