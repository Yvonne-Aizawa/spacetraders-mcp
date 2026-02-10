use std::sync::{Arc, Mutex};

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{ServerCapabilities, ServerInfo};
use rmcp::{ServerHandler, schemars, tool};
use rusqlite::Connection;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use spacetraders::apis::{accounts_api, configuration::Configuration, contracts_api};
use spacetraders::models::{FactionSymbol, RegisterRequest};
use tracing_subscriber::EnvFilter;

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct RegisterParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// Starting faction. Recommended: COSMIC for new players.
    /// Valid values: COSMIC, VOID, GALACTIC, QUANTUM, DOMINION, ASTRO, CORSAIRS,
    /// OBSIDIAN, AEGIS, UNITED, SOLITARY, COBALT, OMEGA, ECHO, LORDS, CULT,
    /// ANCIENTS, SHADOW, ETHEREAL
    faction: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct ListContractsParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
}

#[derive(Clone)]
struct SpaceTradersServer {
    tool_router: ToolRouter<Self>,
    token: String,
    db: Arc<Mutex<Connection>>,
}

#[rmcp::tool_router]
impl SpaceTradersServer {
    /// List all agents saved in the local database.
    /// Returns each agent's symbol and token.
    #[tool(name = "list_accounts")]
    async fn list_accounts(&self) -> String {
        let db = self.db.lock().unwrap();
        let mut stmt = match db.prepare("SELECT symbol, token FROM agents ORDER BY symbol") {
            Ok(s) => s,
            Err(e) => return format!("Database error: {e}"),
        };
        let rows: Vec<(String, String)> = match stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .and_then(|rows| rows.collect())
        {
            Ok(r) => r,
            Err(e) => return format!("Query error: {e}"),
        };
        if rows.is_empty() {
            return "No agents found in database.".to_string();
        }
        let mut out = format!("Agents ({}):\n", rows.len());
        for (symbol, token) in &rows {
            out.push_str(&format!("\n- {symbol}\n  Token: {token}\n"));
        }
        out
    }
    /// List contracts for a registered agent.
    /// Looks up the agent token from the local database and fetches their contracts.
    #[tool(name = "list_contracts")]
    async fn list_contracts(&self, params: Parameters<ListContractsParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();

        let token = {
            let db = self.db.lock().unwrap();
            match db.query_row(
                "SELECT token FROM agents WHERE symbol = ?1",
                rusqlite::params![symbol],
                |row| row.get::<_, String>(0),
            ) {
                Ok(t) => t,
                Err(_) => return format!("Error: agent '{symbol}' not found in database."),
            }
        };

        let mut config = Configuration::default();
        config.bearer_access_token = Some(token);

        match contracts_api::get_contracts(&config, None, None).await {
            Ok(response) => {
                let contracts = &response.data;
                if contracts.is_empty() {
                    return format!("No contracts found for agent {symbol}.");
                }
                let mut out = format!("Contracts for {symbol} ({}):\n", contracts.len());
                for c in contracts {
                    let status = if c.fulfilled {
                        "FULFILLED"
                    } else if c.accepted {
                        "ACCEPTED"
                    } else {
                        "PENDING"
                    };
                    out.push_str(&format!(
                        "\n- {} [{:?}] ({})\n  Faction: {}\n  Deadline: {}\n  Payment: {} on accept, {} on fulfill\n",
                        c.id,
                        c.r#type,
                        status,
                        c.faction_symbol,
                        c.terms.deadline,
                        c.terms.payment.on_accepted,
                        c.terms.payment.on_fulfilled,
                    ));
                    if let Some(deliver) = &c.terms.deliver {
                        for d in deliver {
                            out.push_str(&format!(
                                "  Deliver: {} {}/{} to {}\n",
                                d.trade_symbol,
                                d.units_fulfilled,
                                d.units_required,
                                d.destination_symbol,
                            ));
                        }
                    }
                }
                out
            }
            Err(e) => format!("Failed to fetch contracts: {e}"),
        }
    }
    /// Register a new agent on SpaceTraders.
    /// Creates a new agent tied to an account with a starting faction,
    /// a command ship, a probe ship, a contract, and 175,000 credits.
    /// Returns the agent token needed for future API calls.
    #[tool(name = "register_account")]
    async fn register_account(&self, params: Parameters<RegisterParams>) -> String {
        let params = params.0;

        let faction = match params.faction.to_uppercase().as_str() {
            "COSMIC" => FactionSymbol::Cosmic,
            "VOID" => FactionSymbol::Void,
            "GALACTIC" => FactionSymbol::Galactic,
            "QUANTUM" => FactionSymbol::Quantum,
            "DOMINION" => FactionSymbol::Dominion,
            "ASTRO" => FactionSymbol::Astro,
            "CORSAIRS" => FactionSymbol::Corsairs,
            "OBSIDIAN" => FactionSymbol::Obsidian,
            "AEGIS" => FactionSymbol::Aegis,
            "UNITED" => FactionSymbol::United,
            "SOLITARY" => FactionSymbol::Solitary,
            "COBALT" => FactionSymbol::Cobalt,
            "OMEGA" => FactionSymbol::Omega,
            "ECHO" => FactionSymbol::Echo,
            "LORDS" => FactionSymbol::Lords,
            "CULT" => FactionSymbol::Cult,
            "ANCIENTS" => FactionSymbol::Ancients,
            "SHADOW" => FactionSymbol::Shadow,
            "ETHEREAL" => FactionSymbol::Ethereal,
            other => return format!("Error: unknown faction '{other}'"),
        };

        let mut config = Configuration::default();
        config.bearer_access_token = Some(self.token.clone());

        let request = RegisterRequest {
            symbol: params.symbol,
            faction: faction,
        };

        match accounts_api::register(&config, request).await {
            Ok(response) => {
                let data = response.data;
                let agent_symbol = &data.agent.symbol;
                let agent_token = &data.token;

                if let Err(e) = self.db.lock().unwrap().execute(
                    "INSERT OR REPLACE INTO agents (symbol, token) VALUES (?1, ?2)",
                    rusqlite::params![agent_symbol, agent_token],
                ) {
                    return format!(
                        "Registration successful but failed to save to database: {e}\n\
                         Agent: {agent_symbol}\n\
                         Token: {agent_token}"
                    );
                }

                format!(
                    "Registration successful!\n\
                     Agent: {}\n\
                     Token: {}\n\
                     Faction: {}\n\
                     Ships: {}\n\
                     Credits: {}\n\n\
                     Agent saved to database.",
                    agent_symbol,
                    agent_token,
                    data.agent.starting_faction,
                    data.ships.len(),
                    data.agent.credits,
                )
            }
            Err(e) => format!("Registration failed: {e}"),
        }
    }
}

#[rmcp::tool_handler]
impl ServerHandler for SpaceTradersServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            instructions: Some(
                "SpaceTraders MCP server. Use register_account to create a new agent.".into(),
            ),
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            ..Default::default()
        }
    }
}

fn init_db(path: &str) -> anyhow::Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS agents (
            symbol TEXT PRIMARY KEY,
            token  TEXT NOT NULL
        );",
    )?;
    Ok(conn)
}

impl SpaceTradersServer {
    fn new(token: String, db: Connection) -> Self {
        Self {
            tool_router: Self::tool_router(),
            token,
            db: Arc::new(Mutex::new(db)),
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();

    dotenvy::from_path(".env").ok();
    let token = std::env::var("TOKEN").expect("TOKEN must be set in .env");

    let db = init_db("spacetraders.db")?;
    let server = SpaceTradersServer::new(token, db);
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    let service = rmcp::ServiceExt::serve(server, (stdin, stdout)).await?;
    service.waiting().await?;

    Ok(())
}
