use espigol_domini::Rol;

use crate::Error;

/// Qui demana l'operació.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Qui {
    Persona {
        /// El número de soci.
        soci: u32,
        alies: String,
        productor: bool,
        rols: Vec<Rol>,
    },
    /// La terminal, sense dir qui és. Només pot fer la primera fitxa.
    Terminal,
    /// Un agent d'IA. Pot consultar i simular, però no desa mai res.
    Agent,
}

impl Qui {
    pub fn nom(&self) -> &str {
        match self {
            Self::Persona { alies, .. } => alies,
            Self::Terminal => "terminal",
            Self::Agent => "agent",
        }
    }

    /// Falla si no s'ha dit qui és.
    pub fn es_algu(&self) -> Result<(), Error> {
        if *self == Self::Terminal {
            return Err(Error::falta_persona());
        }
        Ok(())
    }

    pub(crate) fn es_administrador(&self) -> bool {
        matches!(self, Self::Persona { rols, .. } if rols.contains(&Rol::Administrador))
    }

    pub fn soci(&self) -> Option<u32> {
        match self {
            Self::Persona { soci, .. } => Some(*soci),
            Self::Terminal | Self::Agent => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Porta {
    Cli,
    Web,
    Mcp,
    WhatsApp,
}

impl Porta {
    pub fn nom(self) -> &'static str {
        match self {
            Self::Cli => "cli",
            Self::Web => "web",
            Self::Mcp => "mcp",
            Self::WhatsApp => "whatsapp",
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
