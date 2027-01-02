/// Un resultat per a persones, com a dades. Cada porta el dibuixa a la seva
/// manera, i per això els números sempre coincideixen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Informe {
    pub titol: String,
    pub files: Vec<Fila>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fila {
    pub concepte: String,
    pub valor: String,
}

impl Informe {
    pub fn nou(titol: impl Into<String>) -> Self {
        Self {
            titol: titol.into(),
            files: Vec::new(),
        }
    }

    pub fn fila(mut self, concepte: impl Into<String>, valor: impl ToString) -> Self {
        self.files.push(Fila {
            concepte: concepte.into(),
            valor: valor.to_string(),
        });
        self
    }

    pub fn markdown(&self) -> String {
        let net = |text: &str| text.replace('|', "\\|").replace('\n', " ");
        let mut sortida = format!("# {}\n\n| Concepte | Valor |\n|---|---:|\n", self.titol);
        for fila in &self.files {
            sortida += &format!("| {} | {} |\n", net(&fila.concepte), net(&fila.valor));
        }
        sortida
    }
}
