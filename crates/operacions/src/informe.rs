/// Un resultat per a persones, com a dades. Cada porta el dibuixa a la seva
/// manera, i per això els números sempre coincideixen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Informe {
    pub titol: String,
    pub files: Vec<Fila>,
    pub seccions: Vec<Seccio>,
    /// Una frase al final, per a qui no ho veu a la web.
    pub nota: Option<String>,
}

/// Un tros d'informe amb la seva pròpia taula.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seccio {
    pub titol: String,
    /// Què s'ha de dir, si no hi ha cap taula.
    pub text: Option<&'static str>,
    pub columnes: &'static [&'static str],
    pub files: Vec<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fila {
    pub concepte: String,
    pub valor: String,
    pub detall: Option<Detall>,
}

/// L'operació que ensenya el detall d'una fila. La web en fa un enllaç.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Detall {
    pub operacio: &'static str,
    /// Les dades que demana: el nom del camp i el valor.
    pub dades: Vec<(&'static str, String)>,
}

impl Informe {
    pub fn nou(titol: impl Into<String>) -> Self {
        Self {
            titol: titol.into(),
            files: Vec::new(),
            seccions: Vec::new(),
            nota: None,
        }
    }

    pub fn fila(mut self, concepte: impl Into<String>, valor: impl ToString) -> Self {
        self.files.push(Fila {
            concepte: concepte.into(),
            valor: valor.to_string(),
            detall: None,
        });
        self
    }

    /// Diu on es veu el detall de la darrera fila.
    pub fn amb_detall(
        mut self,
        operacio: &'static str,
        dades: Vec<(&'static str, String)>,
    ) -> Self {
        if let Some(fila) = self.files.last_mut() {
            fila.detall = Some(Detall { operacio, dades });
        }
        self
    }

    pub fn markdown(&self) -> String {
        let net = |text: &str| text.replace('|', "\\|").replace('\n', " ");
        let mut sortida = format!("# {}\n", self.titol);
        if !self.files.is_empty() || (self.seccions.is_empty() && self.nota.is_none()) {
            sortida += "\n| Concepte | Valor |\n|---|---:|\n";
        }
        for fila in &self.files {
            sortida += &format!("| {} | {} |\n", net(&fila.concepte), net(&fila.valor));
        }
        for seccio in &self.seccions {
            sortida += &format!("\n## {}\n", net(&seccio.titol));
            if let Some(text) = seccio.text {
                sortida += &format!("\n{text}\n");
            }
            if !seccio.files.is_empty() {
                let ratlles = "---|".repeat(seccio.columnes.len());
                sortida += &format!("\n| {} |\n|{ratlles}\n", seccio.columnes.join(" | "));
            }
            for fila in &seccio.files {
                let caselles: Vec<_> = fila.iter().map(|c| net(c)).collect();
                sortida += &format!("| {} |\n", caselles.join(" | "));
            }
        }
        if let Some(nota) = &self.nota {
            sortida += &format!("\n{nota}\n");
        }
        sortida
    }
}
