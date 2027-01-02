use std::fmt;
use std::sync::Arc;

use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::{
    Anotacio, Camp, Context, Error, Informe, Magatzem, Permis, Porta, Qui, Rellotge, Transaccio,
    Valor, any, copies, dades, registre, soci,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Ho fa tot menys desar.
    Simula,
    Desa,
}

/// Què apunta al registre una operació, a partir del que li han demanat i del
/// que torna.
pub(crate) type Apunta<Sortida> = fn(&Value, &Sortida) -> Apunt;

/// Una operació, amb els tipus del que demana i del que torna.
pub(crate) trait Operacio {
    type Entrada: DeserializeOwned + JsonSchema;
    type Sortida: Serialize;

    /// Grup i acció, separats per un punt: `any.obre`.
    const NOM: &'static str;
    const TITOL: &'static str;
    const DESCRIPCIO: &'static str;
    const PERMIS: Permis;
    /// Si canvia dades. Les que només consulten no s'apunten al registre.
    const ESCRIU: bool;
    /// Si un agent la pot demanar. Si escriu, només la pot simular.
    const PER_A_AGENTS: bool;
    /// Què se n'apunta al registre. Una operació que escriu ho ha de dir, encara
    /// que sigui «cap dada»: si no, no compila.
    const APUNTA: Option<Apunta<Self::Sortida>> = None;

    fn executa(
        context: &Context,
        t: &mut dyn Transaccio,
        entrada: Self::Entrada,
    ) -> Result<Self::Sortida, Error>;
    fn informe(sortida: &Self::Sortida) -> Informe;
}

/// El que una operació deixa escrit al registre.
pub(crate) struct Apunt {
    /// El número i l'àlies del soci afectat.
    pub soci: Option<(u32, String)>,
    pub entrada: Value,
    /// Què hi havia abans i què hi ha ara.
    pub valors: Vec<Valor>,
}

impl Default for Apunt {
    fn default() -> Self {
        Self {
            soci: None,
            entrada: Value::Object(serde_json::Map::new()),
            valors: Vec::new(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Resposta {
    /// El resultat per a programes.
    pub dades: Value,
    /// El mateix resultat, per a persones.
    pub informe: Informe,
    /// Si s'ha desat cap canvi.
    pub desat: bool,
}

/// Una resposta pot dur dades personals, i per això no s'escriu sencera.
impl fmt::Debug for Resposta {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Resposta")
            .field("desat", &self.desat)
            .finish_non_exhaustive()
    }
}

type Executa = fn(&Context, &mut dyn Transaccio, Value) -> Result<(Value, Informe, Apunt), Error>;

/// El que les portes saben d'una operació.
#[derive(Clone, Debug)]
pub struct Definicio {
    pub nom: &'static str,
    pub titol: &'static str,
    pub descripcio: &'static str,
    pub permis: Permis,
    pub escriu: bool,
    pub per_a_agents: bool,
    /// Esquema JSON del que demana.
    pub esquema: Value,
    pub camps: Vec<Camp>,
    executa: Executa,
}

impl Definicio {
    fn de<O: Operacio>() -> Self {
        const { assert!(O::ESCRIU == O::APUNTA.is_some()) };
        let esquema = schemars::schema_for!(O::Entrada).to_value();
        let camps = Camp::de_l_esquema(&esquema)
            .unwrap_or_else(|e| panic!("l'operació {} està mal definida: {e}", O::NOM));
        Self {
            nom: O::NOM,
            titol: O::TITOL,
            descripcio: O::DESCRIPCIO,
            permis: O::PERMIS,
            escriu: O::ESCRIU,
            per_a_agents: O::PER_A_AGENTS,
            esquema,
            camps,
            executa: |context, t, entrada| {
                // L'error de serde no es copia: hi podria sortir una dada personal.
                let llegida = serde_json::from_value(entrada.clone()).map_err(|_| {
                    Error::DadesIncorrectes("les dades no estan ben escrites".into())
                })?;
                let sortida = O::executa(context, t, llegida)?;
                let dades =
                    serde_json::to_value(&sortida).map_err(|e| Error::Intern(e.to_string()))?;
                let apunt =
                    O::APUNTA.map_or_else(Apunt::default, |apunta| apunta(&entrada, &sortida));
                Ok((dades, O::informe(&sortida), apunt))
            },
        }
    }

    /// Si aquesta persona o aquest agent la pot demanar.
    pub fn deixa(&self, qui: &Qui) -> bool {
        match qui {
            Qui::Persona { rols, .. } => self.permis.deixa(rols),
            Qui::Agent => self.per_a_agents,
            Qui::Terminal => self.nom == soci::Crea::NOM,
        }
    }

    /// Diu en català què hi falta o què hi sobra, abans de llegir-ho.
    fn comprova_camps(&self, entrada: &Value) -> Result<(), Error> {
        let Some(valors) = entrada.as_object() else {
            return Err(Error::DadesIncorrectes(
                "l'entrada ha de ser un objecte".into(),
            ));
        };
        if let Some(camp) = self
            .camps
            .iter()
            .find(|c| c.obligatori && !valors.contains_key(&c.nom))
        {
            return Err(Error::FaltaCamp {
                nom: camp.nom.clone(),
                titol: camp.titol.clone(),
            });
        }
        if let Some(nom) = valors
            .keys()
            .find(|n| !self.camps.iter().any(|c| c.nom == **n))
        {
            return Err(Error::DadesIncorrectes(format!(
                "no hi ha cap dada que es digui «{nom}»"
            )));
        }
        for camp in &self.camps {
            if let Some(valor) = valors.get(&camp.nom) {
                camp.comprova(valor)?;
            }
        }
        Ok(())
    }
}

/// La llista de totes les operacions, i l'única manera d'executar-les.
pub struct Cataleg {
    definicions: Vec<Definicio>,
    pub(crate) magatzem: Arc<dyn Magatzem>,
    pub(crate) rellotge: Arc<dyn Rellotge>,
}

impl Cataleg {
    pub fn nou(magatzem: Arc<dyn Magatzem>, rellotge: Arc<dyn Rellotge>) -> Self {
        Self {
            definicions: Self::totes(),
            magatzem,
            rellotge,
        }
    }

    /// Cada operació nova s'ha d'afegir aquí.
    pub fn totes() -> Vec<Definicio> {
        vec![
            Definicio::de::<any::Obre>(),
            Definicio::de::<any::Mostra>(),
            Definicio::de::<any::Llista>(),
            Definicio::de::<dades::Mostra>(),
            Definicio::de::<dades::Canvia>(),
            Definicio::de::<soci::Crea>(),
            Definicio::de::<soci::Llista>(),
            Definicio::de::<soci::Mostra>(),
            Definicio::de::<soci::Canvia>(),
            Definicio::de::<soci::Rols>(),
            Definicio::de::<soci::Baixa>(),
            Definicio::de::<soci::Reactiva>(),
            Definicio::de::<registre::Mostra>(),
            Definicio::de::<copies::Mostra>(),
            Definicio::de::<copies::Provada>(),
        ]
    }

    pub fn definicions(&self) -> &[Definicio] {
        &self.definicions
    }

    /// Les operacions que aquesta persona o aquest agent pot demanar.
    pub fn definicions_per_a(&self, qui: &Qui) -> impl Iterator<Item = &Definicio> {
        self.definicions.iter().filter(move |d| d.deixa(qui))
    }

    pub fn definicio(&self, nom: &str) -> Result<&Definicio, Error> {
        self.definicions
            .iter()
            .find(|d| d.nom == nom)
            .ok_or_else(|| Error::OperacioDesconeguda(nom.to_owned()))
    }

    pub fn executa(
        &self,
        qui: &Qui,
        porta: Porta,
        nom: &str,
        entrada: Value,
        mode: Mode,
    ) -> Result<Resposta, Error> {
        let definicio = self.definicio(nom)?;
        if !definicio.deixa(qui) {
            qui.es_algu()?;
            return Err(Error::SensePermis(format!(
                "{} no té permís per fer «{}»",
                qui.nom(),
                definicio.titol
            )));
        }
        let desa = definicio.escriu && mode == Mode::Desa;
        if desa && *qui == Qui::Agent {
            return Err(Error::SensePermis(
                "un agent no pot desar cap canvi: només el pot simular".into(),
            ));
        }
        definicio.comprova_camps(&entrada)?;

        let mut resultat = None;
        self.magatzem.transaccio(desa, &mut |t| {
            let context = Context {
                qui,
                porta,
                ara: self.rellotge.ara(),
            };
            let (dades, informe, apunt) = (definicio.executa)(&context, t, entrada.clone())?;
            resultat = Some((dades, informe));
            if desa {
                t.anota(&Anotacio {
                    quan: context.ara,
                    qui: qui.nom().to_owned(),
                    qui_soci: qui.soci(),
                    porta: porta.nom(),
                    operacio: definicio.nom,
                    soci: apunt.soci,
                    entrada: apunt.entrada,
                    valors: apunt.valors,
                })?;
            }
            Ok(())
        })?;
        let (dades, informe) = resultat
            .ok_or_else(|| Error::Intern("el magatzem no ha executat l'operació".into()))?;
        Ok(Resposta {
            dades,
            informe,
            desat: desa,
        })
    }
}

#[cfg(all(test, feature = "proves"))]
mod proves {
    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::Rol;
    use crate::proves::{MagatzemEnMemoria, RellotgeFix, persona};

    #[derive(Deserialize, JsonSchema)]
    struct Res {}

    /// Una operació inventada que escriu, no toca doblers i torna el `Context`.
    struct Inventada<const PER_A_AGENTS: bool>;

    impl<const PER_A_AGENTS: bool> Operacio for Inventada<PER_A_AGENTS> {
        type Entrada = Res;
        type Sortida = Value;

        const NOM: &'static str = if PER_A_AGENTS {
            "prova.oberta"
        } else {
            "prova.tancada"
        };
        const TITOL: &'static str = "Prova";
        const DESCRIPCIO: &'static str = "Una prova.";
        const PERMIS: Permis = Permis::Tothom;
        const ESCRIU: bool = true;
        const PER_A_AGENTS: bool = PER_A_AGENTS;
        const APUNTA: Option<Apunta<Value>> = Some(|_, _| Apunt::default());

        fn executa(c: &Context, _: &mut dyn Transaccio, _: Res) -> Result<Value, Error> {
            Ok(json!([c.qui.nom(), c.porta.nom(), c.ara]))
        }

        fn informe(_: &Value) -> Informe {
            Informe::nou("Prova")
        }
    }

    fn cataleg() -> (Cataleg, Arc<MagatzemEnMemoria>) {
        let magatzem = Arc::new(MagatzemEnMemoria::default());
        let cataleg = Cataleg {
            definicions: vec![
                Definicio::de::<Inventada<true>>(),
                Definicio::de::<Inventada<false>>(),
            ],
            magatzem: magatzem.clone(),
            rellotge: Arc::new(RellotgeFix(1_000)),
        };
        (cataleg, magatzem)
    }

    #[test]
    fn una_operacio_sap_qui_la_demana_per_on_i_quan() {
        let (c, _) = cataleg();
        let aina = persona("Aina", Rol::Administrador);
        let resposta = c
            .executa(&aina, Porta::Web, "prova.tancada", json!({}), Mode::Desa)
            .unwrap();
        assert_eq!(resposta.dades, json!(["Aina", "web", 1_000]));
    }

    #[test]
    fn un_agent_no_veu_ni_pot_demanar_el_que_no_es_per_a_agents() {
        let (c, magatzem) = cataleg();
        let noms: Vec<_> = c.definicions_per_a(&Qui::Agent).map(|d| d.nom).collect();
        assert_eq!(noms, ["prova.oberta"]);
        for mode in [Mode::Simula, Mode::Desa] {
            assert!(matches!(
                c.executa(&Qui::Agent, Porta::Mcp, "prova.tancada", json!({}), mode),
                Err(Error::SensePermis(_))
            ));
        }
        assert!(magatzem.registre().is_empty());
    }

    #[test]
    fn un_agent_no_desa_res_encara_que_no_siguin_doblers() {
        let (c, magatzem) = cataleg();
        let demana = |mode| c.executa(&Qui::Agent, Porta::Mcp, "prova.oberta", json!({}), mode);
        assert!(demana(Mode::Simula).is_ok());
        assert!(matches!(demana(Mode::Desa), Err(Error::SensePermis(_))));
        assert!(magatzem.registre().is_empty());
    }
}
