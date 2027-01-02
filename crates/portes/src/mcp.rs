//! La porta per als agents d'IA. Cada operació que és per a agents hi
//! surt com una eina. Les que canvien dades només se simulen.

use std::sync::Arc;

use espigol_operacions::{Cataleg, Definicio, Mode, Porta, Qui};
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ListToolsResult,
    PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler, ServiceExt};
use serde_json::Value;

/// Atén un agent per l'entrada i la sortida estàndard fins que se'n va.
pub async fn serveix(cataleg: Arc<Cataleg>) -> Result<(), Box<dyn std::error::Error>> {
    Servidor { cataleg }
        .serve(rmcp::transport::stdio())
        .await?
        .waiting()
        .await?;
    Ok(())
}

struct Servidor {
    cataleg: Arc<Cataleg>,
}

/// Els noms de les eines no poden dur punts.
fn nom_eina(definicio: &Definicio) -> String {
    definicio.nom.replace('.', "_")
}

fn eina(definicio: &Definicio) -> Tool {
    let mut descripcio = definicio.descripcio.to_owned();
    if definicio.escriu {
        descripcio += " Només ho simula: no desa res. Una persona ho ha de confirmar a la web o a la terminal.";
    }
    let esquema = definicio.esquema.as_object().cloned().unwrap_or_default();
    Tool::new(nom_eina(definicio), descripcio, Arc::new(esquema))
}

impl ServerHandler for Servidor {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let eines = self
            .cataleg
            .definicions_per_a(&Qui::Agent)
            .map(eina)
            .collect();
        Ok(ListToolsResult::with_all_items(eines))
    }

    async fn call_tool(
        &self,
        peticio: CallToolRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let definicio = self
            .cataleg
            .definicions_per_a(&Qui::Agent)
            .find(|d| nom_eina(d) == peticio.name)
            .ok_or_else(|| {
                ErrorData::invalid_params(format!("l'eina «{}» no existeix", peticio.name), None)
            })?;
        let (nom, escriu) = (definicio.nom, definicio.escriu);
        let entrada = Value::Object(peticio.arguments.unwrap_or_default());
        let cataleg = self.cataleg.clone();
        let resultat = tokio::task::spawn_blocking(move || {
            cataleg.executa(&Qui::Agent, Porta::Mcp, nom, entrada, Mode::Simula)
        })
        .await
        .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
        Ok(match resultat {
            Ok(resposta) => {
                let mut text = resposta.informe.markdown();
                if escriu {
                    text += "\nSimulació: no s'ha desat res.\n";
                }
                let mut r = CallToolResult::success(vec![ContentBlock::text(text)]);
                r.structured_content = Some(resposta.dades);
                r
            }
            Err(e) => CallToolResult::error(vec![ContentBlock::text(e.to_string())]),
        }
        .into())
    }
}
