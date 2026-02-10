use std::sync::{Arc, Mutex};

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{ServerCapabilities, ServerInfo};
use rmcp::{ServerHandler, schemars, tool};
use rusqlite::Connection;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use spacetraders::apis::{
    accounts_api, agents_api, configuration::Configuration, contracts_api, factions_api, fleet_api,
    systems_api,
};
use spacetraders::models::{
    DeliverContractRequest, FactionSymbol, InstallMountRequest, InstallShipModuleRequest,
    JettisonRequest, JumpShipRequest, NavigateShipRequest, PurchaseCargoRequest,
    PurchaseShipRequest, RegisterRequest, RemoveMountRequest, RemoveShipModuleRequest,
    SellCargoRequest, ShipRefineRequest, ShipType, SupplyConstructionRequest, TradeSymbol,
    TransferCargoRequest,
};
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
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct AcceptContractParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The contract ID to accept
    contract_id: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetMyAgentParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct ListFactionsParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetMyFactionsParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct NegotiateContractParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol to use for negotiation (must be at a faction HQ)
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct ListSystemsParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// Page number (default 1). Each page returns up to 20 systems.
    /// There are ~8,500 systems total.
    #[serde(default)]
    page: Option<i32>,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetShipyardParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The system symbol (e.g. "X1-DF55")
    system_symbol: String,
    /// The waypoint symbol of the shipyard (e.g. "X1-DF55-20250Z")
    waypoint_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct PurchaseShipParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The type of ship to purchase (e.g. "SHIP_MINING_DRONE", "SHIP_LIGHT_HAULER").
    /// Valid values: SHIP_PROBE, SHIP_MINING_DRONE, SHIP_SIPHON_DRONE, SHIP_INTERCEPTOR,
    /// SHIP_LIGHT_HAULER, SHIP_COMMAND_FRIGATE, SHIP_EXPLORER, SHIP_HEAVY_FREIGHTER,
    /// SHIP_LIGHT_SHUTTLE, SHIP_ORE_HOUND, SHIP_REFINING_FREIGHTER, SHIP_SURVEYOR,
    /// SHIP_BULK_FREIGHTER
    ship_type: String,
    /// The waypoint symbol of the shipyard to purchase from (e.g. "X1-DF55-20250Z")
    waypoint_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct ListShipsParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct NavigateShipParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The symbol of the ship to navigate (e.g. "AGENT-1")
    ship_symbol: String,
    /// The waypoint symbol to navigate to (e.g. "X1-DF55-20250Z")
    waypoint_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct OrbitShipParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The symbol of the ship to put into orbit (e.g. "AGENT-1")
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct DockShipParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The symbol of the ship to dock (e.g. "AGENT-1")
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct RefuelShipParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The symbol of the ship to refuel (e.g. "AGENT-1")
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct ExtractResourcesParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The symbol of the ship to extract with (e.g. "AGENT-1"). Must have a mining mount.
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetCargoParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The symbol of the ship (e.g. "AGENT-1")
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct JettisonParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The symbol of the ship (e.g. "AGENT-1")
    ship_symbol: String,
    /// The trade good symbol to jettison (e.g. "IRON_ORE", "COPPER_ORE", "PRECIOUS_STONES")
    trade_symbol: String,
    /// The number of units to jettison
    units: i32,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct DeliverContractParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The contract ID to deliver goods to
    contract_id: String,
    /// The symbol of the ship delivering the goods (must be at the delivery destination)
    ship_symbol: String,
    /// The trade good symbol to deliver (e.g. "IRON_ORE")
    trade_symbol: String,
    /// The number of units to deliver
    units: i32,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct FulfillContractParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The contract ID to fulfill
    contract_id: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct SellCargoParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The symbol of the ship to sell cargo from (e.g. "AGENT-1")
    ship_symbol: String,
    /// The trade good symbol to sell (e.g. "IRON_ORE", "COPPER_ORE")
    trade_symbol: String,
    /// The number of units to sell
    units: i32,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct CreateSurveyParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The symbol of the ship to survey with (must have a surveyor mount)
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct SiphonResourcesParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The symbol of the ship to siphon with (must have a siphon mount and gas processor module)
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetMarketParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The system symbol (e.g. "X1-DF55")
    system_symbol: String,
    /// The waypoint symbol of the market (e.g. "X1-DF55-20250Z")
    waypoint_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct SearchAsteroidsParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The system symbol to search in (e.g. "X1-DF55")
    system_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetShipParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetShipCooldownParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetShipNavParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct UpdateShipNavParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
    /// The flight mode to set. Valid values: DRIFT, STEALTH, CRUISE, BURN
    flight_mode: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct JumpShipParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
    /// The waypoint symbol of the jump gate to jump to
    waypoint_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct WarpShipParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
    /// The waypoint symbol to warp to
    waypoint_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct ScanSystemsParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct ScanWaypointsParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct ScanShipsParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct ExtractWithSurveyParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
    /// The survey signature to use
    signature: String,
    /// The waypoint symbol the survey is for
    survey_symbol: String,
    /// Comma-separated deposit symbols (e.g. "IRON_ORE,COPPER_ORE")
    deposits: String,
    /// The expiration timestamp of the survey
    expiration: String,
    /// The size of the survey: SMALL, MODERATE, or LARGE
    size: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct PurchaseCargoParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
    /// The trade good symbol to purchase (e.g. "FUEL", "IRON_ORE")
    trade_symbol: String,
    /// The number of units to purchase
    units: i32,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct RefineCargoParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
    /// What to produce. Valid values: IRON, COPPER, SILVER, GOLD, ALUMINUM, PLATINUM, URANITE, MERITIUM, FUEL
    produce: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct TransferCargoParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol to transfer FROM (e.g. "AGENT-1")
    ship_symbol: String,
    /// The trade good symbol to transfer
    trade_symbol: String,
    /// The number of units to transfer
    units: i32,
    /// The ship symbol to transfer TO
    target_ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct RepairShipParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetRepairCostParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct ScrapShipParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetScrapValueParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetShipModulesParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct InstallModuleParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
    /// The module symbol to install (from cargo)
    module_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct RemoveModuleParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
    /// The module symbol to remove
    module_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetShipMountsParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct InstallMountParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
    /// The mount symbol to install (from cargo)
    mount_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct RemoveMountParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol (e.g. "AGENT-1")
    ship_symbol: String,
    /// The mount symbol to remove
    mount_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetSystemParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The system symbol (e.g. "X1-DF55")
    system_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetWaypointParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The system symbol (e.g. "X1-DF55")
    system_symbol: String,
    /// The waypoint symbol (e.g. "X1-DF55-20250Z")
    waypoint_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetConstructionParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The system symbol
    system_symbol: String,
    /// The waypoint symbol
    waypoint_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct SupplyConstructionParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The system symbol
    system_symbol: String,
    /// The waypoint symbol
    waypoint_symbol: String,
    /// The ship symbol delivering materials
    ship_symbol: String,
    /// The trade good symbol to supply
    trade_symbol: String,
    /// The number of units to supply
    units: i32,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetJumpGateParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The system symbol
    system_symbol: String,
    /// The waypoint symbol of the jump gate
    waypoint_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct ChartWaypointParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The ship symbol to use for charting
    ship_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct ListAgentsParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// Page number (default 1)
    #[serde(default)]
    page: Option<i32>,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetAgentParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The agent symbol to look up
    agent_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetAccountParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetAgentEventsParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetContractParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The contract ID
    contract_id: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct GetFactionParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The faction symbol (e.g. "COSMIC", "VOID")
    faction_symbol: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct SearchWaypointsParams {
    /// Agent symbol (3-14 characters, will be uppercased)
    symbol: String,
    /// The system symbol to search in (e.g. "X1-DF55")
    system_symbol: String,
    /// Filter by waypoint trait (e.g. "SHIPYARD", "MARKETPLACE", "MINING")
    #[serde(default)]
    traits: Option<String>,
    /// Filter by waypoint type (e.g. "PLANET", "MOON", "ORBITAL_STATION")
    #[serde(default)]
    waypoint_type: Option<String>,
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
            out.push_str(&format!("\n- {symbol}\n"));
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
                        "\n- Id: {}\n  Type: {:?}\n  Status: {}\n  Faction: {}\n  Deadline: {}\n  Payment: {} on accept, {} on fulfill\n",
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
    /// Get the current agent's details including credits, headquarters, and ship count.
    #[tool(name = "get_my_agent")]
    async fn get_my_agent(&self, params: Parameters<GetMyAgentParams>) -> String {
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

        match agents_api::get_my_agent(&config).await {
            Ok(response) => {
                let agent = &response.data;
                format!(
                    "Agent: {}\n\
                     Credits: {}\n\
                     Headquarters: {}\n\
                     Starting faction: {}\n\
                     Ships: {}",
                    agent.symbol,
                    agent.credits,
                    agent.headquarters,
                    agent.starting_faction,
                    agent.ship_count,
                )
            }
            Err(e) => format!("Failed to fetch agent: {e}"),
        }
    }
    /// List all factions in the game with their details and traits.
    #[tool(name = "list_factions")]
    async fn list_factions(&self, params: Parameters<ListFactionsParams>) -> String {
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

        let mut all_factions = Vec::new();
        let mut page = 1;
        let limit = 20;

        loop {
            match factions_api::get_factions(&config, Some(page), Some(limit)).await {
                Ok(response) => {
                    all_factions.extend(response.data);
                    let total = response.meta.total;
                    if (page * limit) >= total {
                        break;
                    }
                    page += 1;
                }
                Err(e) => return format!("Failed to fetch factions: {e}"),
            }
        }

        if all_factions.is_empty() {
            return "No factions found.".to_string();
        }

        let mut out = format!("Factions ({}):\n", all_factions.len());
        for f in &all_factions {
            let trait_names: Vec<&str> = f.traits.iter().map(|t| t.name.as_str()).collect();
            out.push_str(&format!(
                "\n- {:?} ({})\n  {}\n  HQ: {}\n  Recruiting: {}\n  Traits: {}\n",
                f.symbol,
                f.name,
                f.description,
                f.headquarters.as_deref().unwrap_or("N/A"),
                f.is_recruiting,
                trait_names.join(", "),
            ));
        }
        out
    }
    /// View your agent's reputation with each faction.
    #[tool(name = "get_my_factions")]
    async fn get_my_factions(&self, params: Parameters<GetMyFactionsParams>) -> String {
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

        let mut all = Vec::new();
        let mut page = 1;
        let limit = 20;

        loop {
            match factions_api::get_my_factions(&config, Some(page), Some(limit)).await {
                Ok(response) => {
                    all.extend(response.data);
                    let total = response.meta.total;
                    if (page * limit) >= total {
                        break;
                    }
                    page += 1;
                }
                Err(e) => return format!("Failed to fetch faction reputation: {e}"),
            }
        }

        if all.is_empty() {
            return format!("No faction reputation data for agent {symbol}.");
        }

        let mut out = format!("Faction reputation for {} ({}):\n", symbol, all.len());
        for f in &all {
            out.push_str(&format!("- {}: {}\n", f.symbol, f.reputation));
        }
        out
    }
    /// Negotiate a new contract using a ship at a faction headquarters.
    /// The ship must be docked at a waypoint that is a faction HQ.
    #[tool(name = "negotiate_contract")]
    async fn negotiate_contract(&self, params: Parameters<NegotiateContractParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;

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

        match contracts_api::negotiate_contract(&config, ship_symbol).await {
            Ok(response) => {
                let c = &response.data.contract;
                let mut out = format!(
                    "New contract negotiated!\n\
                     Id: {}\n\
                     Type: {:?}\n\
                     Faction: {}\n\
                     Deadline: {}\n\
                     Payment: {} on accept, {} on fulfill",
                    c.id,
                    c.r#type,
                    c.faction_symbol,
                    c.terms.deadline,
                    c.terms.payment.on_accepted,
                    c.terms.payment.on_fulfilled,
                );
                if let Some(deliver) = &c.terms.deliver {
                    out.push_str("\nDelivery requirements:");
                    for d in deliver {
                        out.push_str(&format!(
                            "\n  {} {}/{} to {}",
                            d.trade_symbol,
                            d.units_fulfilled,
                            d.units_required,
                            d.destination_symbol,
                        ));
                    }
                }
                out
            }
            Err(e) => format!("Failed to negotiate contract: {e}"),
        }
    }
    /// Accept a contract for a registered agent.
    /// Looks up the agent token from the local database and accepts the specified contract.
    #[tool(name = "accept_contract")]
    async fn accept_contract(&self, params: Parameters<AcceptContractParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let contract_id = &params.0.contract_id;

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

        match contracts_api::accept_contract(&config, contract_id).await {
            Ok(response) => {
                let data = &response.data;
                let c = &data.contract;
                let agent = &data.agent;
                format!(
                    "Contract {} accepted!\n\
                     Agent: {} (credits: {})\n\
                     Type: {:?}\n\
                     Faction: {}\n\
                     Deadline: {}\n\
                     Payment: {} on accept, {} on fulfill",
                    c.id,
                    agent.symbol,
                    agent.credits,
                    c.r#type,
                    c.faction_symbol,
                    c.terms.deadline,
                    c.terms.payment.on_accepted,
                    c.terms.payment.on_fulfilled,
                )
            }
            Err(e) => format!("Failed to accept contract: {e}"),
        }
    }
    /// List systems in the universe (paginated).
    /// Returns up to 20 systems per page. Use the page parameter to browse.
    #[tool(name = "list_systems")]
    async fn list_systems(&self, params: Parameters<ListSystemsParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let page = params.0.page.unwrap_or(1);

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

        match systems_api::get_systems(&config, Some(page), Some(20)).await {
            Ok(response) => {
                let systems = &response.data;
                let total = response.meta.total;
                let mut out = format!(
                    "Systems (page {}, showing {}, total {}):\n",
                    page,
                    systems.len(),
                    total,
                );
                for s in systems {
                    let faction_names: Vec<String> = s
                        .factions
                        .iter()
                        .map(|f| format!("{:?}", f.symbol))
                        .collect();
                    out.push_str(&format!(
                        "\n- {} [{:?}] ({}, {})\n  Sector: {} | Waypoints: {} | Factions: {}\n",
                        s.symbol,
                        s.r#type,
                        s.x,
                        s.y,
                        s.sector_symbol,
                        s.waypoints.len(),
                        if faction_names.is_empty() {
                            "none".to_string()
                        } else {
                            faction_names.join(", ")
                        },
                    ));
                }
                out
            }
            Err(e) => format!("Failed to fetch systems: {e}"),
        }
    }
    /// Search for waypoints in a system with optional filters.
    /// Use traits filter to find specific locations like SHIPYARD or MARKETPLACE.
    #[tool(name = "search_waypoints")]
    async fn search_waypoints(&self, params: Parameters<SearchWaypointsParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let system_symbol = &params.0.system_symbol;
        let traits = params.0.traits.as_deref();
        let waypoint_type = params.0.waypoint_type.as_deref();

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

        let mut all_waypoints = Vec::new();
        let mut page = 1;
        let limit = 20;

        loop {
            match systems_api::get_system_waypoints(
                &config,
                system_symbol,
                Some(page),
                Some(limit),
                waypoint_type,
                traits,
            )
            .await
            {
                Ok(response) => {
                    all_waypoints.extend(response.data);
                    let total = response.meta.total;
                    if (page * limit) >= total {
                        break;
                    }
                    page += 1;
                }
                Err(e) => return format!("Failed to fetch waypoints: {e}"),
            }
        }

        if all_waypoints.is_empty() {
            let mut msg = format!("No waypoints found in system {system_symbol}");
            if let Some(t) = traits {
                msg.push_str(&format!(" with trait {t}"));
            }
            if let Some(t) = waypoint_type {
                msg.push_str(&format!(" of type {t}"));
            }
            msg.push('.');
            return msg;
        }

        let mut out = format!(
            "Waypoints in {} ({}):\n",
            system_symbol,
            all_waypoints.len()
        );
        for wp in &all_waypoints {
            let trait_names: Vec<&str> = wp.traits.iter().map(|t| t.name.as_str()).collect();
            out.push_str(&format!(
                "\n- {} [{:?}] ({}, {})\n  Traits: {}\n",
                wp.symbol,
                wp.r#type,
                wp.x,
                wp.y,
                trait_names.join(", "),
            ));
        }
        out
    }
    /// List all ships owned by an agent.
    /// Returns each ship's symbol, type, location, status, fuel, and cargo summary.
    #[tool(name = "list_ships")]
    async fn list_ships(&self, params: Parameters<ListShipsParams>) -> String {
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

        let mut all_ships = Vec::new();
        let mut page = 1;
        let limit = 20;

        loop {
            match fleet_api::get_my_ships(&config, Some(page), Some(limit)).await {
                Ok(response) => {
                    all_ships.extend(response.data);
                    let total = response.meta.total;
                    if (page * limit) >= total {
                        break;
                    }
                    page += 1;
                }
                Err(e) => return format!("Failed to fetch ships: {e}"),
            }
        }

        if all_ships.is_empty() {
            return format!("No ships found for agent {symbol}.");
        }

        let mut out = format!("Ships for {} ({}):\n", symbol, all_ships.len());
        for ship in &all_ships {
            out.push_str(&format!(
                "\n- {} ({:?})\n  Location: {} ({})\n  Status: {:?} | Flight mode: {:?}\n  Fuel: {}/{}\n  Cargo: {}/{}\n",
                ship.symbol,
                ship.registration.role,
                ship.nav.waypoint_symbol,
                ship.nav.system_symbol,
                ship.nav.status,
                ship.nav.flight_mode,
                ship.fuel.current,
                ship.fuel.capacity,
                ship.cargo.units,
                ship.cargo.capacity,
            ));
        }
        out
    }
    /// Navigate a ship to a waypoint.
    /// The ship must be in orbit to navigate. It will arrive after a travel time
    /// based on distance, engine speed, and flight mode. The ship's status changes
    /// to IN_TRANSIT during travel.
    #[tool(name = "navigate_ship")]
    async fn navigate_ship(&self, params: Parameters<NavigateShipParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
        let waypoint_symbol = params.0.waypoint_symbol;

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

        let request = NavigateShipRequest { waypoint_symbol };

        match fleet_api::navigate_ship(&config, ship_symbol, request).await {
            Ok(response) => {
                let data = &response.data;
                let nav = &data.nav;
                let fuel = &data.fuel;
                let route = &nav.route;
                let mut out = format!(
                    "Ship {} navigating to {}.\n\
                     Status: {:?}\n\
                     Flight mode: {:?}\n\
                     Route: {} -> {}\n\
                     Departure: {}\n\
                     Arrival: {}\n\
                     Fuel: {}/{}",
                    ship_symbol,
                    nav.waypoint_symbol,
                    nav.status,
                    nav.flight_mode,
                    route.origin.symbol,
                    route.destination.symbol,
                    route.departure_time,
                    route.arrival,
                    fuel.current,
                    fuel.capacity,
                );
                if let Some(consumed) = &fuel.consumed {
                    out.push_str(&format!(" (consumed {})", consumed.amount));
                }
                if !data.events.is_empty() {
                    out.push_str("\nEvents:");
                    for event in &data.events {
                        out.push_str(&format!(
                            "\n- {:?}: {} ({:?})",
                            event.symbol, event.description, event.component
                        ));
                    }
                }
                out
            }
            Err(e) => format!("Failed to navigate ship: {e}"),
        }
    }
    /// Move a ship into orbit at its current location.
    /// The ship must be docked to enter orbit. A ship in orbit can navigate to other waypoints.
    #[tool(name = "orbit_ship")]
    async fn orbit_ship(&self, params: Parameters<OrbitShipParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;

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

        match fleet_api::orbit_ship(&config, ship_symbol).await {
            Ok(response) => {
                let nav = &response.data.nav;
                format!(
                    "Ship {} is now in orbit.\n\
                     Location: {} ({})\n\
                     Status: {:?}\n\
                     Flight mode: {:?}",
                    ship_symbol,
                    nav.waypoint_symbol,
                    nav.system_symbol,
                    nav.status,
                    nav.flight_mode,
                )
            }
            Err(e) => format!("Failed to orbit ship: {e}"),
        }
    }
    /// Dock a ship at its current waypoint.
    /// The ship must be in orbit to dock. Docking is required for certain actions
    /// like refueling, trading, and repairs.
    #[tool(name = "dock_ship")]
    async fn dock_ship(&self, params: Parameters<DockShipParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;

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

        match fleet_api::dock_ship(&config, ship_symbol).await {
            Ok(response) => {
                let nav = &response.data.nav;
                format!(
                    "Ship {} is now docked.\n\
                     Location: {} ({})\n\
                     Status: {:?}\n\
                     Flight mode: {:?}",
                    ship_symbol,
                    nav.waypoint_symbol,
                    nav.system_symbol,
                    nav.status,
                    nav.flight_mode,
                )
            }
            Err(e) => format!("Failed to dock ship: {e}"),
        }
    }
    /// Refuel a ship at its current waypoint.
    /// The ship must be docked at a waypoint with a marketplace that sells fuel.
    /// Refuels to maximum capacity.
    #[tool(name = "refuel_ship")]
    async fn refuel_ship(&self, params: Parameters<RefuelShipParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;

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

        match fleet_api::refuel_ship(&config, ship_symbol, None).await {
            Ok(response) => {
                let data = &response.data;
                let fuel = &data.fuel;
                let tx = &data.transaction;
                format!(
                    "Ship {} refueled!\n\
                     Fuel: {}/{}\n\
                     Cost: {} credits ({} units at {} per unit)\n\
                     Agent credits: {}",
                    ship_symbol,
                    fuel.current,
                    fuel.capacity,
                    tx.total_price,
                    tx.units,
                    tx.price_per_unit,
                    data.agent.credits,
                )
            }
            Err(e) => format!("Failed to refuel ship: {e}"),
        }
    }
    /// Extract resources from a waypoint (e.g. an asteroid).
    /// The ship must be in orbit at an extractable waypoint and have a mining laser mount.
    /// Triggers a cooldown after extraction.
    #[tool(name = "extract_resources")]
    async fn extract_resources(&self, params: Parameters<ExtractResourcesParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;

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

        match fleet_api::extract_resources(&config, ship_symbol).await {
            Ok(response) => {
                let data = &response.data;
                let extraction = &data.extraction;
                let cooldown = &data.cooldown;
                let cargo = &data.cargo;
                let mut out = format!(
                    "Extraction successful!\n\
                     Yield: {} x{}\n\
                     Cooldown: {}s (expires: {})\n\
                     Cargo: {}/{}",
                    extraction.r#yield.symbol,
                    extraction.r#yield.units,
                    cooldown.remaining_seconds,
                    cooldown.expiration.as_deref().unwrap_or("N/A"),
                    cargo.units,
                    cargo.capacity,
                );
                if !cargo.inventory.is_empty() {
                    out.push_str("\nInventory:");
                    for item in &cargo.inventory {
                        out.push_str(&format!("\n  {} x{}", item.symbol, item.units));
                    }
                }
                if !data.events.is_empty() {
                    out.push_str("\nEvents:");
                    for event in &data.events {
                        out.push_str(&format!(
                            "\n- {:?}: {} ({:?})",
                            event.symbol, event.description, event.component
                        ));
                    }
                }
                out
            }
            Err(e) => format!("Failed to extract resources: {e}"),
        }
    }
    /// Survey a waypoint to discover extraction deposits.
    /// The ship must be in orbit at an extractable waypoint and have a surveyor mount.
    /// Surveys expire after a time and can be used with extract_resources_with_survey for better yields.
    #[tool(name = "create_survey")]
    async fn create_survey(&self, params: Parameters<CreateSurveyParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;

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

        match fleet_api::create_survey(&config, ship_symbol).await {
            Ok(response) => {
                let data = &response.data;
                let cooldown = &data.cooldown;
                let mut out = format!(
                    "Survey complete!\nCooldown: {}s (expires: {})\nSurveys ({}):\n",
                    cooldown.remaining_seconds,
                    cooldown.expiration.as_deref().unwrap_or("N/A"),
                    data.surveys.len(),
                );
                for survey in &data.surveys {
                    let deposits: Vec<String> = survey
                        .deposits
                        .iter()
                        .map(|d| format!("{}", d.symbol))
                        .collect();
                    out.push_str(&format!(
                        "\n- Signature: {}\n  Waypoint: {}\n  Size: {:?}\n  Expires: {}\n  Deposits: {}\n",
                        survey.signature,
                        survey.symbol,
                        survey.size,
                        survey.expiration,
                        deposits.join(", "),
                    ));
                }
                out
            }
            Err(e) => format!("Failed to create survey: {e}"),
        }
    }
    /// Siphon resources from a gas giant or similar waypoint.
    /// The ship must be in orbit and have a siphon mount and gas processor module.
    /// Triggers a cooldown after siphoning.
    #[tool(name = "siphon_resources")]
    async fn siphon_resources(&self, params: Parameters<SiphonResourcesParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;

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

        match fleet_api::siphon_resources(&config, ship_symbol).await {
            Ok(response) => {
                let data = &response.data;
                let siphon = &data.siphon;
                let cooldown = &data.cooldown;
                let cargo = &data.cargo;
                let mut out = format!(
                    "Siphon successful!\n\
                     Yield: {} x{}\n\
                     Cooldown: {}s (expires: {})\n\
                     Cargo: {}/{}",
                    siphon.r#yield.symbol,
                    siphon.r#yield.units,
                    cooldown.remaining_seconds,
                    cooldown.expiration.as_deref().unwrap_or("N/A"),
                    cargo.units,
                    cargo.capacity,
                );
                if !cargo.inventory.is_empty() {
                    out.push_str("\nInventory:");
                    for item in &cargo.inventory {
                        out.push_str(&format!("\n  {} x{}", item.symbol, item.units));
                    }
                }
                if !data.events.is_empty() {
                    out.push_str("\nEvents:");
                    for event in &data.events {
                        out.push_str(&format!(
                            "\n- {:?}: {} ({:?})",
                            event.symbol, event.description, event.component
                        ));
                    }
                }
                out
            }
            Err(e) => format!("Failed to siphon resources: {e}"),
        }
    }
    /// View a ship's cargo hold contents.
    /// Returns the cargo capacity, current units, and a list of all items.
    #[tool(name = "get_cargo")]
    async fn get_cargo(&self, params: Parameters<GetCargoParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;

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

        match fleet_api::get_my_ship_cargo(&config, ship_symbol).await {
            Ok(response) => {
                let cargo = &response.data;
                let mut out = format!(
                    "Cargo for {} ({}/{}):\n",
                    ship_symbol, cargo.units, cargo.capacity,
                );
                if cargo.inventory.is_empty() {
                    out.push_str("  (empty)");
                } else {
                    for item in &cargo.inventory {
                        out.push_str(&format!(
                            "- {} x{} ({})\n",
                            item.symbol, item.units, item.name,
                        ));
                    }
                }
                out
            }
            Err(e) => format!("Failed to get cargo: {e}"),
        }
    }
    /// Jettison cargo from a ship into space (destroys the goods).
    /// Use this to free up cargo space when needed.
    #[tool(name = "jettison")]
    async fn jettison(&self, params: Parameters<JettisonParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
        let trade_symbol_str = params.0.trade_symbol.to_uppercase();
        let units = params.0.units;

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

        let trade_symbol: TradeSymbol =
            match serde_json::from_value(serde_json::json!(trade_symbol_str)) {
                Ok(t) => t,
                Err(_) => return format!("Error: unknown trade symbol '{trade_symbol_str}'."),
            };

        let mut config = Configuration::default();
        config.bearer_access_token = Some(token);

        let request = JettisonRequest {
            symbol: trade_symbol,
            units,
        };

        match fleet_api::jettison(&config, ship_symbol, request).await {
            Ok(response) => {
                let cargo = &response.data.cargo;
                let mut out = format!(
                    "Jettisoned {} x{} from {}.\nCargo: {}/{}\n",
                    trade_symbol_str, units, ship_symbol, cargo.units, cargo.capacity,
                );
                if cargo.inventory.is_empty() {
                    out.push_str("  (empty)");
                } else {
                    for item in &cargo.inventory {
                        out.push_str(&format!("- {} x{}\n", item.symbol, item.units));
                    }
                }
                out
            }
            Err(e) => format!("Failed to jettison cargo: {e}"),
        }
    }
    /// View market data at a waypoint.
    /// Shows imports, exports, exchange goods, and (if a ship is present) detailed
    /// trade goods with buy/sell prices, supply levels, and trade volumes.
    #[tool(name = "get_market")]
    async fn get_market(&self, params: Parameters<GetMarketParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let system_symbol = &params.0.system_symbol;
        let waypoint_symbol = &params.0.waypoint_symbol;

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

        match systems_api::get_market(&config, system_symbol, waypoint_symbol).await {
            Ok(response) => {
                let market = &response.data;
                let mut out = format!("Market at {}:\n", market.symbol);

                if !market.exports.is_empty() {
                    out.push_str("\nExports:\n");
                    for g in &market.exports {
                        out.push_str(&format!("- {} ({})\n", g.symbol, g.name));
                    }
                }
                if !market.imports.is_empty() {
                    out.push_str("\nImports:\n");
                    for g in &market.imports {
                        out.push_str(&format!("- {} ({})\n", g.symbol, g.name));
                    }
                }
                if !market.exchange.is_empty() {
                    out.push_str("\nExchange:\n");
                    for g in &market.exchange {
                        out.push_str(&format!("- {} ({})\n", g.symbol, g.name));
                    }
                }

                if let Some(trade_goods) = &market.trade_goods {
                    out.push_str(&format!("\nTrade goods ({}):\n", trade_goods.len()));
                    for tg in trade_goods {
                        out.push_str(&format!(
                            "\n- {} ({:?})\n  Buy: {} | Sell: {}\n  Supply: {:?}",
                            tg.symbol, tg.r#type, tg.purchase_price, tg.sell_price, tg.supply,
                        ));
                        if let Some(activity) = &tg.activity {
                            out.push_str(&format!(" | Activity: {:?}", activity));
                        }
                        out.push_str(&format!("\n  Trade volume: {}\n", tg.trade_volume));
                    }
                } else {
                    out.push_str(
                        "\nNote: Detailed trade data (prices, supply) hidden. Send a ship to this waypoint to see them.\n",
                    );
                }

                if let Some(transactions) = &market.transactions {
                    if !transactions.is_empty() {
                        out.push_str(&format!(
                            "\nRecent transactions ({}):\n",
                            transactions.len()
                        ));
                        for tx in transactions.iter().take(10) {
                            out.push_str(&format!(
                                "- {} {:?} {} x{} for {} credits ({} per unit)\n",
                                tx.ship_symbol,
                                tx.r#type,
                                tx.trade_symbol,
                                tx.units,
                                tx.total_price,
                                tx.price_per_unit,
                            ));
                        }
                    }
                }

                out
            }
            Err(e) => format!("Failed to fetch market: {e}"),
        }
    }
    /// Sell cargo from a ship at the local market.
    /// The ship must be docked at a waypoint with a marketplace that accepts the good.
    #[tool(name = "sell_cargo")]
    async fn sell_cargo(&self, params: Parameters<SellCargoParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
        let trade_symbol_str = params.0.trade_symbol.to_uppercase();
        let units = params.0.units;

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

        let trade_symbol: TradeSymbol =
            match serde_json::from_value(serde_json::json!(trade_symbol_str)) {
                Ok(t) => t,
                Err(_) => return format!("Error: unknown trade symbol '{trade_symbol_str}'."),
            };

        let mut config = Configuration::default();
        config.bearer_access_token = Some(token);

        let request = SellCargoRequest {
            symbol: trade_symbol,
            units,
        };

        match fleet_api::sell_cargo(&config, ship_symbol, request).await {
            Ok(response) => {
                let data = &response.data;
                let tx = &data.transaction;
                let cargo = &data.cargo;
                format!(
                    "Sold {} x{} for {} credits ({} per unit).\n\
                     Agent credits: {}\n\
                     Cargo: {}/{}",
                    tx.trade_symbol,
                    tx.units,
                    tx.total_price,
                    tx.price_per_unit,
                    data.agent.credits,
                    cargo.units,
                    cargo.capacity,
                )
            }
            Err(e) => format!("Failed to sell cargo: {e}"),
        }
    }
    /// Deliver cargo to fulfill a contract.
    /// The ship must be at the contract's delivery destination and have the required goods in cargo.
    #[tool(name = "deliver_contract")]
    async fn deliver_contract(&self, params: Parameters<DeliverContractParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let contract_id = &params.0.contract_id;
        let ship_symbol = params.0.ship_symbol;
        let trade_symbol = params.0.trade_symbol.to_uppercase();
        let units = params.0.units;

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

        let request = DeliverContractRequest {
            ship_symbol,
            trade_symbol,
            units,
        };

        match contracts_api::deliver_contract(&config, contract_id, request).await {
            Ok(response) => {
                let data = &response.data;
                let c = &data.contract;
                let cargo = &data.cargo;
                let mut out = format!(
                    "Delivery successful!\n\
                     Contract: {} ({:?})\n\
                     Cargo: {}/{}",
                    c.id, c.r#type, cargo.units, cargo.capacity,
                );
                if let Some(deliver) = &c.terms.deliver {
                    out.push_str("\nDelivery progress:");
                    for d in deliver {
                        out.push_str(&format!(
                            "\n  {} {}/{} to {}",
                            d.trade_symbol,
                            d.units_fulfilled,
                            d.units_required,
                            d.destination_symbol,
                        ));
                    }
                }
                out
            }
            Err(e) => format!("Failed to deliver contract: {e}"),
        }
    }
    /// Fulfill a completed contract to receive payment.
    /// All delivery requirements must be met before fulfilling.
    #[tool(name = "fulfill_contract")]
    async fn fulfill_contract(&self, params: Parameters<FulfillContractParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let contract_id = &params.0.contract_id;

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

        match contracts_api::fulfill_contract(&config, contract_id).await {
            Ok(response) => {
                let data = &response.data;
                let c = &data.contract;
                let agent = &data.agent;
                format!(
                    "Contract {} fulfilled!\n\
                     Type: {:?}\n\
                     Agent: {} (credits: {})\n\
                     Payment: {} on accept, {} on fulfill",
                    c.id,
                    c.r#type,
                    agent.symbol,
                    agent.credits,
                    c.terms.payment.on_accepted,
                    c.terms.payment.on_fulfilled,
                )
            }
            Err(e) => format!("Failed to fulfill contract: {e}"),
        }
    }
    /// Search for asteroids in a system.
    /// Finds all asteroid-type waypoints (ENGINEERED_ASTEROID, ASTEROID, ASTEROID_FIELD, ASTEROID_BASE)
    /// which are potential mining locations. Engineered asteroids are closest to starting locations
    /// and are recommended for new miners.
    #[tool(name = "search_asteroids")]
    async fn search_asteroids(&self, params: Parameters<SearchAsteroidsParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let system_symbol = &params.0.system_symbol;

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

        let asteroid_types = [
            "ENGINEERED_ASTEROID",
            "ASTEROID",
            "ASTEROID_FIELD",
            "ASTEROID_BASE",
        ];

        let mut all_waypoints = Vec::new();

        for asteroid_type in &asteroid_types {
            let mut page = 1;
            let limit = 20;
            loop {
                match systems_api::get_system_waypoints(
                    &config,
                    system_symbol,
                    Some(page),
                    Some(limit),
                    Some(asteroid_type),
                    None,
                )
                .await
                {
                    Ok(response) => {
                        all_waypoints.extend(response.data);
                        let total = response.meta.total;
                        if (page * limit) >= total {
                            break;
                        }
                        page += 1;
                    }
                    Err(e) => return format!("Failed to fetch waypoints: {e}"),
                }
            }
        }

        if all_waypoints.is_empty() {
            return format!("No asteroids found in system {system_symbol}.");
        }

        let mut out = format!(
            "Asteroids in {} ({}):\n",
            system_symbol,
            all_waypoints.len()
        );
        for wp in &all_waypoints {
            let trait_names: Vec<&str> = wp.traits.iter().map(|t| t.name.as_str()).collect();
            out.push_str(&format!(
                "\n- {} [{:?}] ({}, {})\n  Traits: {}\n",
                wp.symbol,
                wp.r#type,
                wp.x,
                wp.y,
                trait_names.join(", "),
            ));
        }
        out
    }
    /// View available ships at a shipyard.
    /// Requires a waypoint with the SHIPYARD trait. Ship details (price, specs)
    /// are only visible if you have a ship present at the waypoint.
    #[tool(name = "get_shipyard")]
    async fn get_shipyard(&self, params: Parameters<GetShipyardParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let system_symbol = &params.0.system_symbol;
        let waypoint_symbol = &params.0.waypoint_symbol;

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

        match systems_api::get_shipyard(&config, system_symbol, waypoint_symbol).await {
            Ok(response) => {
                let shipyard = &response.data;
                let mut out = format!("Shipyard at {}:\n", shipyard.symbol);
                out.push_str(&format!(
                    "Modifications fee: {}\n",
                    shipyard.modifications_fee
                ));

                out.push_str(&format!(
                    "\nShip types available ({}):\n",
                    shipyard.ship_types.len()
                ));
                for st in &shipyard.ship_types {
                    out.push_str(&format!("- {:?}\n", st.r#type));
                }

                if let Some(ships) = &shipyard.ships {
                    out.push_str(&format!("\nShips for purchase ({}):\n", ships.len()));
                    for ship in ships {
                        out.push_str(&format!(
                            "\n- {} ({:?})\n  Price: {} credits\n  Supply: {:?}",
                            ship.name, ship.r#type, ship.purchase_price, ship.supply,
                        ));
                        if let Some(activity) = &ship.activity {
                            out.push_str(&format!("  Activity: {:?}", activity));
                        }
                        out.push_str(&format!(
                            "\n  Frame: {}\n  Reactor: {}\n  Engine: {}\n  Modules: {}\n  Mounts: {}\n",
                            ship.frame.name,
                            ship.reactor.name,
                            ship.engine.name,
                            ship.modules.iter().map(|m| m.name.as_str()).collect::<Vec<_>>().join(", "),
                            ship.mounts.iter().map(|m| m.name.as_str()).collect::<Vec<_>>().join(", "),
                        ));
                    }
                } else {
                    out.push_str(
                        "\nNote: Ship details (prices, specs) are hidden. Send a ship to this waypoint to see them.\n",
                    );
                }

                if let Some(transactions) = &shipyard.transactions {
                    if !transactions.is_empty() {
                        out.push_str(&format!(
                            "\nRecent transactions ({}):\n",
                            transactions.len()
                        ));
                        for tx in transactions {
                            out.push_str(&format!(
                                "- {} bought {} for {} credits ({})\n",
                                tx.agent_symbol, tx.ship_type, tx.price, tx.timestamp,
                            ));
                        }
                    }
                }

                out
            }
            Err(e) => format!("Failed to fetch shipyard: {e}"),
        }
    }
    /// Purchase a ship from a shipyard.
    /// Requires the agent to have enough credits and a shipyard at the specified waypoint.
    #[tool(name = "purchase_ship")]
    async fn purchase_ship(&self, params: Parameters<PurchaseShipParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_type_str = params.0.ship_type.to_uppercase();
        let waypoint_symbol = params.0.waypoint_symbol;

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

        let ship_type: ShipType = match serde_json::from_value(serde_json::json!(ship_type_str)) {
            Ok(t) => t,
            Err(_) => {
                return format!(
                    "Error: unknown ship type '{ship_type_str}'. Valid values: SHIP_PROBE, SHIP_MINING_DRONE, SHIP_SIPHON_DRONE, SHIP_INTERCEPTOR, SHIP_LIGHT_HAULER, SHIP_COMMAND_FRIGATE, SHIP_EXPLORER, SHIP_HEAVY_FREIGHTER, SHIP_LIGHT_SHUTTLE, SHIP_ORE_HOUND, SHIP_REFINING_FREIGHTER, SHIP_SURVEYOR, SHIP_BULK_FREIGHTER"
                );
            }
        };

        let mut config = Configuration::default();
        config.bearer_access_token = Some(token);

        let request = PurchaseShipRequest {
            ship_type,
            waypoint_symbol,
        };

        match fleet_api::purchase_ship(&config, request).await {
            Ok(response) => {
                let data = &response.data;
                let ship = &data.ship;
                let agent = &data.agent;
                let tx = &data.transaction;
                format!(
                    "Ship purchased!\n\
                     Ship: {} ({:?})\n\
                     Location: {}\n\
                     Agent: {} (credits: {})\n\
                     Transaction: {} credits for {} at {}",
                    ship.symbol,
                    ship.registration.role,
                    ship.nav.waypoint_symbol,
                    agent.symbol,
                    agent.credits,
                    tx.price,
                    tx.ship_type,
                    tx.waypoint_symbol,
                )
            }
            Err(e) => format!("Failed to purchase ship: {e}"),
        }
    }
    /// Get detailed information about a specific ship.
    #[tool(name = "get_ship")]
    async fn get_ship(&self, params: Parameters<GetShipParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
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
        match fleet_api::get_my_ship(&config, ship_symbol).await {
            Ok(response) => {
                let ship = &response.data;
                format!(
                    "Ship: {} ({:?})\nLocation: {} ({})\nStatus: {:?} | Flight mode: {:?}\nFuel: {}/{}\nCargo: {}/{}\nFrame: {}\nReactor: {}\nEngine: {}\nModules: {}\nMounts: {}",
                    ship.symbol,
                    ship.registration.role,
                    ship.nav.waypoint_symbol,
                    ship.nav.system_symbol,
                    ship.nav.status,
                    ship.nav.flight_mode,
                    ship.fuel.current,
                    ship.fuel.capacity,
                    ship.cargo.units,
                    ship.cargo.capacity,
                    ship.frame.name,
                    ship.reactor.name,
                    ship.engine.name,
                    ship.modules
                        .iter()
                        .map(|m| m.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", "),
                    ship.mounts
                        .iter()
                        .map(|m| m.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", "),
                )
            }
            Err(e) => format!("Failed to get ship: {e}"),
        }
    }
    /// Get the cooldown status of a ship.
    #[tool(name = "get_ship_cooldown")]
    async fn get_ship_cooldown(&self, params: Parameters<GetShipCooldownParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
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
        match fleet_api::get_ship_cooldown(&config, ship_symbol).await {
            Ok(response) => {
                let cd = &response.data;
                format!(
                    "Cooldown for {}:\nTotal: {}s\nRemaining: {}s\nExpires: {}",
                    cd.ship_symbol,
                    cd.total_seconds,
                    cd.remaining_seconds,
                    cd.expiration.as_deref().unwrap_or("N/A"),
                )
            }
            Err(e) => format!("Failed to get cooldown: {e}"),
        }
    }
    /// Get the navigation status of a ship.
    #[tool(name = "get_ship_nav")]
    async fn get_ship_nav(&self, params: Parameters<GetShipNavParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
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
        match fleet_api::get_ship_nav(&config, ship_symbol).await {
            Ok(response) => {
                let nav = &response.data;
                format!(
                    "Nav for {}:\nSystem: {}\nWaypoint: {}\nStatus: {:?}\nFlight mode: {:?}\nRoute: {} -> {}\nDeparture: {}\nArrival: {}",
                    ship_symbol,
                    nav.system_symbol,
                    nav.waypoint_symbol,
                    nav.status,
                    nav.flight_mode,
                    nav.route.origin.symbol,
                    nav.route.destination.symbol,
                    nav.route.departure_time,
                    nav.route.arrival,
                )
            }
            Err(e) => format!("Failed to get nav: {e}"),
        }
    }
    /// Update a ship's flight mode (DRIFT, STEALTH, CRUISE, BURN).
    #[tool(name = "update_ship_nav")]
    async fn update_ship_nav(&self, params: Parameters<UpdateShipNavParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
        let flight_mode_str = params.0.flight_mode.to_uppercase();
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
        let flight_mode = match serde_json::from_value(serde_json::json!(flight_mode_str)) {
            Ok(fm) => fm,
            Err(_) => {
                return format!(
                    "Error: unknown flight mode '{flight_mode_str}'. Valid: DRIFT, STEALTH, CRUISE, BURN"
                );
            }
        };
        let mut config = Configuration::default();
        config.bearer_access_token = Some(token);
        let request = spacetraders::models::PatchShipNavRequest {
            flight_mode: Some(flight_mode),
        };
        match fleet_api::patch_ship_nav(&config, ship_symbol, Some(request)).await {
            Ok(response) => {
                let nav = &response.data.nav;
                format!(
                    "Ship {} flight mode updated.\nStatus: {:?}\nFlight mode: {:?}\nLocation: {} ({})",
                    ship_symbol,
                    nav.status,
                    nav.flight_mode,
                    nav.waypoint_symbol,
                    nav.system_symbol,
                )
            }
            Err(e) => format!("Failed to update nav: {e}"),
        }
    }
    /// Jump a ship to another system via a jump gate. Consumes antimatter fuel.
    #[tool(name = "jump_ship")]
    async fn jump_ship(&self, params: Parameters<JumpShipParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
        let waypoint_symbol = params.0.waypoint_symbol;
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
        let request = JumpShipRequest { waypoint_symbol };
        match fleet_api::jump_ship(&config, ship_symbol, request).await {
            Ok(response) => {
                let data = &response.data;
                let nav = &data.nav;
                let cd = &data.cooldown;
                format!(
                    "Ship {} jumped!\nLocation: {} ({})\nCooldown: {}s\nCredits: {}",
                    ship_symbol,
                    nav.waypoint_symbol,
                    nav.system_symbol,
                    cd.remaining_seconds,
                    data.agent.credits,
                )
            }
            Err(e) => format!("Failed to jump: {e}"),
        }
    }
    /// Warp a ship to a waypoint in another system. Uses fuel.
    #[tool(name = "warp_ship")]
    async fn warp_ship(&self, params: Parameters<WarpShipParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
        let waypoint_symbol = params.0.waypoint_symbol;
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
        let request = NavigateShipRequest { waypoint_symbol };
        match fleet_api::warp_ship(&config, ship_symbol, request).await {
            Ok(response) => {
                let data = &response.data;
                let nav = &data.nav;
                let fuel = &data.fuel;
                format!(
                    "Ship {} warping to {}.\nStatus: {:?}\nRoute: {} -> {}\nArrival: {}\nFuel: {}/{}",
                    ship_symbol,
                    nav.waypoint_symbol,
                    nav.status,
                    nav.route.origin.symbol,
                    nav.route.destination.symbol,
                    nav.route.arrival,
                    fuel.current,
                    fuel.capacity,
                )
            }
            Err(e) => format!("Failed to warp: {e}"),
        }
    }
    /// Scan nearby systems from the ship's current location.
    #[tool(name = "scan_systems")]
    async fn scan_systems(&self, params: Parameters<ScanSystemsParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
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
        match fleet_api::create_ship_system_scan(&config, ship_symbol).await {
            Ok(response) => {
                let data = &response.data;
                let cd = &data.cooldown;
                let mut out = format!(
                    "Systems scan complete!\nCooldown: {}s\nSystems ({}):\n",
                    cd.remaining_seconds,
                    data.systems.len()
                );
                for s in &data.systems {
                    out.push_str(&format!(
                        "- {} [{:?}] ({}, {}) distance: {}\n",
                        s.symbol, s.r#type, s.x, s.y, s.distance
                    ));
                }
                out
            }
            Err(e) => format!("Failed to scan systems: {e}"),
        }
    }
    /// Scan waypoints in the current system.
    #[tool(name = "scan_waypoints")]
    async fn scan_waypoints(&self, params: Parameters<ScanWaypointsParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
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
        match fleet_api::create_ship_waypoint_scan(&config, ship_symbol).await {
            Ok(response) => {
                let data = &response.data;
                let cd = &data.cooldown;
                let mut out = format!(
                    "Waypoint scan complete!\nCooldown: {}s\nWaypoints ({}):\n",
                    cd.remaining_seconds,
                    data.waypoints.len()
                );
                for wp in &data.waypoints {
                    let traits: Vec<&str> = wp.traits.iter().map(|t| t.name.as_str()).collect();
                    out.push_str(&format!(
                        "- {} [{:?}] ({}, {}) Traits: {}\n",
                        wp.symbol,
                        wp.r#type,
                        wp.x,
                        wp.y,
                        traits.join(", ")
                    ));
                }
                out
            }
            Err(e) => format!("Failed to scan waypoints: {e}"),
        }
    }
    /// Scan nearby ships.
    #[tool(name = "scan_ships")]
    async fn scan_ships(&self, params: Parameters<ScanShipsParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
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
        match fleet_api::create_ship_ship_scan(&config, ship_symbol).await {
            Ok(response) => {
                let data = &response.data;
                let cd = &data.cooldown;
                let mut out = format!(
                    "Ship scan complete!\nCooldown: {}s\nShips ({}):\n",
                    cd.remaining_seconds,
                    data.ships.len()
                );
                for s in &data.ships {
                    out.push_str(&format!(
                        "- {} ({:?}) at {} [{:?}]\n",
                        s.symbol, s.registration.role, s.nav.waypoint_symbol, s.nav.status
                    ));
                }
                out
            }
            Err(e) => format!("Failed to scan ships: {e}"),
        }
    }
    /// Extract resources using a survey for better yields.
    #[tool(name = "extract_with_survey")]
    async fn extract_with_survey(&self, params: Parameters<ExtractWithSurveyParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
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
        let deposits: Vec<spacetraders::models::SurveyDeposit> = params
            .0
            .deposits
            .split(',')
            .map(|d| d.trim().to_uppercase())
            .filter(|d| !d.is_empty())
            .map(|d| {
                let sym: TradeSymbol =
                    serde_json::from_value(serde_json::json!(d)).unwrap_or_default();
                spacetraders::models::SurveyDeposit { symbol: sym }
            })
            .collect();
        let size: spacetraders::models::SurveySize =
            match serde_json::from_value(serde_json::json!(params.0.size.to_uppercase())) {
                Ok(s) => s,
                Err(_) => {
                    return format!(
                        "Error: unknown survey size '{}'. Valid: SMALL, MODERATE, LARGE",
                        params.0.size
                    );
                }
            };
        let survey = spacetraders::models::Survey {
            signature: params.0.signature,
            symbol: params.0.survey_symbol,
            deposits,
            expiration: params.0.expiration,
            size,
        };
        let mut config = Configuration::default();
        config.bearer_access_token = Some(token);
        match fleet_api::extract_resources_with_survey(&config, ship_symbol, Some(survey)).await {
            Ok(response) => {
                let data = &response.data;
                let extraction = &data.extraction;
                let cooldown = &data.cooldown;
                let cargo = &data.cargo;
                let mut out = format!(
                    "Extraction (with survey) successful!\nYield: {} x{}\nCooldown: {}s\nCargo: {}/{}",
                    extraction.r#yield.symbol,
                    extraction.r#yield.units,
                    cooldown.remaining_seconds,
                    cargo.units,
                    cargo.capacity,
                );
                if !cargo.inventory.is_empty() {
                    out.push_str("\nInventory:");
                    for item in &cargo.inventory {
                        out.push_str(&format!("\n  {} x{}", item.symbol, item.units));
                    }
                }
                out
            }
            Err(e) => format!("Failed to extract with survey: {e}"),
        }
    }
    /// Purchase cargo from the local market.
    /// The ship must be docked at a waypoint with a marketplace.
    #[tool(name = "purchase_cargo")]
    async fn purchase_cargo(&self, params: Parameters<PurchaseCargoParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
        let trade_symbol_str = params.0.trade_symbol.to_uppercase();
        let units = params.0.units;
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
        let trade_symbol: TradeSymbol =
            match serde_json::from_value(serde_json::json!(trade_symbol_str)) {
                Ok(t) => t,
                Err(_) => return format!("Error: unknown trade symbol '{trade_symbol_str}'."),
            };
        let mut config = Configuration::default();
        config.bearer_access_token = Some(token);
        let request = PurchaseCargoRequest {
            symbol: trade_symbol,
            units,
        };
        match fleet_api::purchase_cargo(&config, ship_symbol, request).await {
            Ok(response) => {
                let data = &response.data;
                let tx = &data.transaction;
                format!(
                    "Purchased {} x{} for {} credits ({} per unit).\nAgent credits: {}\nCargo: {}/{}",
                    tx.trade_symbol,
                    tx.units,
                    tx.total_price,
                    tx.price_per_unit,
                    data.agent.credits,
                    data.cargo.units,
                    data.cargo.capacity,
                )
            }
            Err(e) => format!("Failed to purchase cargo: {e}"),
        }
    }
    /// Refine raw materials into processed goods. Ship must have a refinery module.
    #[tool(name = "refine_cargo")]
    async fn refine_cargo(&self, params: Parameters<RefineCargoParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
        let produce_str = params.0.produce.to_uppercase();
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
        let produce = match serde_json::from_value(serde_json::json!(produce_str)) {
            Ok(p) => p,
            Err(_) => {
                return format!(
                    "Error: unknown produce type '{produce_str}'. Valid: IRON, COPPER, SILVER, GOLD, ALUMINUM, PLATINUM, URANITE, MERITIUM, FUEL"
                );
            }
        };
        let mut config = Configuration::default();
        config.bearer_access_token = Some(token);
        let request = ShipRefineRequest { produce };
        match fleet_api::ship_refine(&config, ship_symbol, request).await {
            Ok(response) => {
                let data = &response.data;
                let mut out = format!(
                    "Refining complete!\nCooldown: {}s\nCargo: {}/{}\n",
                    data.cooldown.remaining_seconds, data.cargo.units, data.cargo.capacity
                );
                if !data.produced.is_empty() {
                    out.push_str("Produced:");
                    for p in &data.produced {
                        out.push_str(&format!("\n  {} x{}", p.trade_symbol, p.units));
                    }
                    out.push('\n');
                }
                if !data.consumed.is_empty() {
                    out.push_str("Consumed:");
                    for c in &data.consumed {
                        out.push_str(&format!("\n  {} x{}", c.trade_symbol, c.units));
                    }
                }
                out
            }
            Err(e) => format!("Failed to refine: {e}"),
        }
    }
    /// Transfer cargo between two ships at the same location.
    #[tool(name = "transfer_cargo")]
    async fn transfer_cargo(&self, params: Parameters<TransferCargoParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
        let trade_symbol_str = params.0.trade_symbol.to_uppercase();
        let units = params.0.units;
        let target = params.0.target_ship_symbol;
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
        let trade_symbol: TradeSymbol =
            match serde_json::from_value(serde_json::json!(trade_symbol_str)) {
                Ok(t) => t,
                Err(_) => return format!("Error: unknown trade symbol '{trade_symbol_str}'."),
            };
        let mut config = Configuration::default();
        config.bearer_access_token = Some(token);
        let request = TransferCargoRequest {
            trade_symbol,
            units,
            ship_symbol: target,
        };
        match fleet_api::transfer_cargo(&config, ship_symbol, request).await {
            Ok(response) => {
                let data = &response.data;
                format!(
                    "Transferred {} x{} from {}.\nSource cargo: {}/{}\nTarget cargo: {}/{}",
                    trade_symbol_str,
                    units,
                    ship_symbol,
                    data.cargo.units,
                    data.cargo.capacity,
                    data.target_cargo.units,
                    data.target_cargo.capacity,
                )
            }
            Err(e) => format!("Failed to transfer cargo: {e}"),
        }
    }
    /// Repair a ship at a shipyard. Ship must be docked.
    #[tool(name = "repair_ship")]
    async fn repair_ship(&self, params: Parameters<RepairShipParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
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
        match fleet_api::repair_ship(&config, ship_symbol).await {
            Ok(response) => {
                let data = &response.data;
                let tx = &data.transaction;
                format!(
                    "Ship {} repaired!\nCost: {} credits\nAgent credits: {}",
                    ship_symbol, tx.total_price, data.agent.credits,
                )
            }
            Err(e) => format!("Failed to repair ship: {e}"),
        }
    }
    /// Get the repair cost estimate for a ship.
    #[tool(name = "get_repair_cost")]
    async fn get_repair_cost(&self, params: Parameters<GetRepairCostParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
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
        match fleet_api::get_repair_ship(&config, ship_symbol).await {
            Ok(response) => {
                let tx = &response.data.transaction;
                format!(
                    "Repair cost for {}: {} credits at {}",
                    ship_symbol, tx.total_price, tx.waypoint_symbol
                )
            }
            Err(e) => format!("Failed to get repair cost: {e}"),
        }
    }
    /// Scrap a ship for credits. This destroys the ship permanently.
    #[tool(name = "scrap_ship")]
    async fn scrap_ship(&self, params: Parameters<ScrapShipParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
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
        match fleet_api::scrap_ship(&config, ship_symbol).await {
            Ok(response) => {
                let data = &response.data;
                let tx = &data.transaction;
                format!(
                    "Ship {} scrapped for {} credits.\nAgent credits: {}",
                    ship_symbol, tx.total_price, data.agent.credits
                )
            }
            Err(e) => format!("Failed to scrap ship: {e}"),
        }
    }
    /// Get the scrap value estimate for a ship.
    #[tool(name = "get_scrap_value")]
    async fn get_scrap_value(&self, params: Parameters<GetScrapValueParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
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
        match fleet_api::get_scrap_ship(&config, ship_symbol).await {
            Ok(response) => {
                let tx = &response.data.transaction;
                format!(
                    "Scrap value for {}: {} credits at {}",
                    ship_symbol, tx.total_price, tx.waypoint_symbol
                )
            }
            Err(e) => format!("Failed to get scrap value: {e}"),
        }
    }
    /// Get the modules installed on a ship.
    #[tool(name = "get_ship_modules")]
    async fn get_ship_modules(&self, params: Parameters<GetShipModulesParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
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
        match fleet_api::get_ship_modules(&config, ship_symbol).await {
            Ok(response) => {
                let modules = &response.data;
                let mut out = format!("Modules on {} ({}):\n", ship_symbol, modules.len());
                for m in modules {
                    out.push_str(&format!("- {} ({:?})\n", m.name, m.symbol));
                }
                out
            }
            Err(e) => format!("Failed to get modules: {e}"),
        }
    }
    /// Install a module on a ship. Module must be in cargo. Ship must be docked at a shipyard.
    #[tool(name = "install_module")]
    async fn install_module(&self, params: Parameters<InstallModuleParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
        let module_symbol = params.0.module_symbol;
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
        let request = InstallShipModuleRequest {
            symbol: module_symbol,
        };
        match fleet_api::install_ship_module(&config, ship_symbol, request).await {
            Ok(response) => {
                let data = &response.data;
                let mut out = format!(
                    "Module installed on {}!\nCost: {} credits\nAgent credits: {}\nCargo: {}/{}\nModules:\n",
                    ship_symbol,
                    data.transaction.total_price,
                    data.agent.credits,
                    data.cargo.units,
                    data.cargo.capacity
                );
                for m in &data.modules {
                    out.push_str(&format!("- {} ({:?})\n", m.name, m.symbol));
                }
                out
            }
            Err(e) => format!("Failed to install module: {e}"),
        }
    }
    /// Remove a module from a ship. Ship must be docked at a shipyard.
    #[tool(name = "remove_module")]
    async fn remove_module(&self, params: Parameters<RemoveModuleParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
        let module_symbol = params.0.module_symbol;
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
        let request = RemoveShipModuleRequest {
            symbol: module_symbol,
        };
        match fleet_api::remove_ship_module(&config, ship_symbol, request).await {
            Ok(response) => {
                let data = &response.data;
                let mut out = format!(
                    "Module removed from {}!\nCost: {} credits\nAgent credits: {}\nCargo: {}/{}\nModules:\n",
                    ship_symbol,
                    data.transaction.total_price,
                    data.agent.credits,
                    data.cargo.units,
                    data.cargo.capacity
                );
                for m in &data.modules {
                    out.push_str(&format!("- {} ({:?})\n", m.name, m.symbol));
                }
                out
            }
            Err(e) => format!("Failed to remove module: {e}"),
        }
    }
    /// Get the mounts installed on a ship.
    #[tool(name = "get_ship_mounts")]
    async fn get_ship_mounts(&self, params: Parameters<GetShipMountsParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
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
        match fleet_api::get_mounts(&config, ship_symbol).await {
            Ok(response) => {
                let mounts = &response.data;
                let mut out = format!("Mounts on {} ({}):\n", ship_symbol, mounts.len());
                for m in mounts {
                    out.push_str(&format!("- {} ({:?})\n", m.name, m.symbol));
                }
                out
            }
            Err(e) => format!("Failed to get mounts: {e}"),
        }
    }
    /// Install a mount on a ship. Mount must be in cargo. Ship must be docked at a shipyard.
    #[tool(name = "install_mount")]
    async fn install_mount(&self, params: Parameters<InstallMountParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
        let mount_symbol = params.0.mount_symbol;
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
        let request = InstallMountRequest {
            symbol: mount_symbol,
        };
        match fleet_api::install_mount(&config, ship_symbol, request).await {
            Ok(response) => {
                let data = &response.data;
                let mut out = format!(
                    "Mount installed on {}!\nCost: {} credits\nAgent credits: {}\nCargo: {}/{}\nMounts:\n",
                    ship_symbol,
                    data.transaction.total_price,
                    data.agent.credits,
                    data.cargo.units,
                    data.cargo.capacity
                );
                for m in &data.mounts {
                    out.push_str(&format!("- {} ({:?})\n", m.name, m.symbol));
                }
                out
            }
            Err(e) => format!("Failed to install mount: {e}"),
        }
    }
    /// Remove a mount from a ship. Ship must be docked at a shipyard.
    #[tool(name = "remove_mount")]
    async fn remove_mount(&self, params: Parameters<RemoveMountParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
        let mount_symbol = params.0.mount_symbol;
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
        let request = RemoveMountRequest {
            symbol: mount_symbol,
        };
        match fleet_api::remove_mount(&config, ship_symbol, request).await {
            Ok(response) => {
                let data = &response.data;
                let mut out = format!(
                    "Mount removed from {}!\nCost: {} credits\nAgent credits: {}\nCargo: {}/{}\nMounts:\n",
                    ship_symbol,
                    data.transaction.total_price,
                    data.agent.credits,
                    data.cargo.units,
                    data.cargo.capacity
                );
                for m in &data.mounts {
                    out.push_str(&format!("- {} ({:?})\n", m.name, m.symbol));
                }
                out
            }
            Err(e) => format!("Failed to remove mount: {e}"),
        }
    }
    /// Get details about a specific system.
    #[tool(name = "get_system")]
    async fn get_system(&self, params: Parameters<GetSystemParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let system_symbol = &params.0.system_symbol;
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
        match systems_api::get_system(&config, system_symbol).await {
            Ok(response) => {
                let s = &response.data;
                let mut out = format!(
                    "System: {} [{:?}] ({}, {})\nSector: {}\nWaypoints ({}):\n",
                    s.symbol,
                    s.r#type,
                    s.x,
                    s.y,
                    s.sector_symbol,
                    s.waypoints.len()
                );
                for wp in &s.waypoints {
                    out.push_str(&format!(
                        "- {} [{:?}] ({}, {})\n",
                        wp.symbol, wp.r#type, wp.x, wp.y
                    ));
                }
                out
            }
            Err(e) => format!("Failed to get system: {e}"),
        }
    }
    /// Get details about a specific waypoint.
    #[tool(name = "get_waypoint")]
    async fn get_waypoint(&self, params: Parameters<GetWaypointParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let system_symbol = &params.0.system_symbol;
        let waypoint_symbol = &params.0.waypoint_symbol;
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
        match systems_api::get_waypoint(&config, system_symbol, waypoint_symbol).await {
            Ok(response) => {
                let wp = &response.data;
                let trait_names: Vec<&str> = wp.traits.iter().map(|t| t.name.as_str()).collect();
                format!(
                    "Waypoint: {} [{:?}] ({}, {})\nSystem: {}\nTraits: {}\nOrbitals: {}",
                    wp.symbol,
                    wp.r#type,
                    wp.x,
                    wp.y,
                    wp.system_symbol,
                    trait_names.join(", "),
                    wp.orbitals
                        .iter()
                        .map(|o| o.symbol.as_str())
                        .collect::<Vec<_>>()
                        .join(", "),
                )
            }
            Err(e) => format!("Failed to get waypoint: {e}"),
        }
    }
    /// Get construction site details at a waypoint.
    #[tool(name = "get_construction")]
    async fn get_construction(&self, params: Parameters<GetConstructionParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let system_symbol = &params.0.system_symbol;
        let waypoint_symbol = &params.0.waypoint_symbol;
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
        match systems_api::get_construction(&config, system_symbol, waypoint_symbol).await {
            Ok(response) => {
                let c = &response.data;
                let mut out = format!(
                    "Construction at {}:\nComplete: {}\nMaterials:\n",
                    c.symbol, c.is_complete
                );
                for m in &c.materials {
                    out.push_str(&format!(
                        "- {} {}/{}\n",
                        m.trade_symbol, m.fulfilled, m.required
                    ));
                }
                out
            }
            Err(e) => format!("Failed to get construction: {e}"),
        }
    }
    /// Supply materials to a construction site.
    #[tool(name = "supply_construction")]
    async fn supply_construction(&self, params: Parameters<SupplyConstructionParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let system_symbol = &params.0.system_symbol;
        let waypoint_symbol = &params.0.waypoint_symbol;
        let ship_symbol = params.0.ship_symbol;
        let trade_symbol_str = params.0.trade_symbol.to_uppercase();
        let units = params.0.units;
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
        let trade_symbol: TradeSymbol =
            match serde_json::from_value(serde_json::json!(trade_symbol_str)) {
                Ok(t) => t,
                Err(_) => return format!("Error: unknown trade symbol '{trade_symbol_str}'."),
            };
        let mut config = Configuration::default();
        config.bearer_access_token = Some(token);
        let request = SupplyConstructionRequest {
            ship_symbol,
            trade_symbol,
            units,
        };
        match systems_api::supply_construction(&config, system_symbol, waypoint_symbol, request)
            .await
        {
            Ok(response) => {
                let data = &response.data;
                let mut out = format!(
                    "Supplied construction at {}!\nCargo: {}/{}\nMaterials:\n",
                    data.construction.symbol, data.cargo.units, data.cargo.capacity
                );
                for m in &data.construction.materials {
                    out.push_str(&format!(
                        "- {} {}/{}\n",
                        m.trade_symbol, m.fulfilled, m.required
                    ));
                }
                out
            }
            Err(e) => format!("Failed to supply construction: {e}"),
        }
    }
    /// Get jump gate details and connections at a waypoint.
    #[tool(name = "get_jump_gate")]
    async fn get_jump_gate(&self, params: Parameters<GetJumpGateParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let system_symbol = &params.0.system_symbol;
        let waypoint_symbol = &params.0.waypoint_symbol;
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
        match systems_api::get_jump_gate(&config, system_symbol, waypoint_symbol).await {
            Ok(response) => {
                let jg = &response.data;
                let mut out = format!(
                    "Jump gate: {}\nConnections ({}):\n",
                    jg.symbol,
                    jg.connections.len()
                );
                for c in &jg.connections {
                    out.push_str(&format!("- {c}\n"));
                }
                out
            }
            Err(e) => format!("Failed to get jump gate: {e}"),
        }
    }
    /// Chart an uncharted waypoint, revealing its details.
    #[tool(name = "chart_waypoint")]
    async fn chart_waypoint(&self, params: Parameters<ChartWaypointParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let ship_symbol = &params.0.ship_symbol;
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
        match fleet_api::create_chart(&config, ship_symbol).await {
            Ok(response) => {
                let data = &response.data;
                let wp = &data.waypoint;
                let chart = &data.chart;
                format!(
                    "Waypoint charted!\nWaypoint: {} [{:?}] ({}, {})\nChart by: {} on {}\nReward: {} credits\nAgent credits: {}",
                    wp.symbol,
                    wp.r#type,
                    wp.x,
                    wp.y,
                    chart.submitted_by,
                    chart.submitted_on,
                    data.transaction.total_price,
                    data.agent.credits,
                )
            }
            Err(e) => format!("Failed to chart waypoint: {e}"),
        }
    }
    /// List public agents (paginated).
    #[tool(name = "list_agents")]
    async fn list_agents(&self, params: Parameters<ListAgentsParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let page = params.0.page.unwrap_or(1);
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
        match agents_api::get_agents(&config, Some(page), Some(20)).await {
            Ok(response) => {
                let mut out = format!("Agents (page {}, total {}):\n", page, response.meta.total);
                for a in &response.data {
                    out.push_str(&format!(
                        "- {} | Credits: {} | HQ: {} | Ships: {}\n",
                        a.symbol, a.credits, a.headquarters, a.ship_count
                    ));
                }
                out
            }
            Err(e) => format!("Failed to list agents: {e}"),
        }
    }
    /// Get public details about a specific agent.
    #[tool(name = "get_agent")]
    async fn get_agent(&self, params: Parameters<GetAgentParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let agent_symbol = &params.0.agent_symbol;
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
        match agents_api::get_agent(&config, agent_symbol).await {
            Ok(response) => {
                let a = &response.data;
                format!(
                    "Agent: {}\nCredits: {}\nHQ: {}\nFaction: {}\nShips: {}",
                    a.symbol, a.credits, a.headquarters, a.starting_faction, a.ship_count
                )
            }
            Err(e) => format!("Failed to get agent: {e}"),
        }
    }
    /// Get your account details.
    #[tool(name = "get_account")]
    async fn get_account(&self, params: Parameters<GetAccountParams>) -> String {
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
        match accounts_api::get_my_account(&config).await {
            Ok(response) => format!("{:?}", response.data),
            Err(e) => format!("Failed to get account: {e}"),
        }
    }
    /// Get recent events for your agent.
    #[tool(name = "get_agent_events")]
    async fn get_agent_events(&self, params: Parameters<GetAgentEventsParams>) -> String {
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
        match agents_api::get_my_agent_events(&config).await {
            Ok(response) => {
                let events = &response.data;
                if events.is_empty() {
                    return format!("No events for agent {symbol}.");
                }
                let mut out = format!("Events for {} ({}):\n", symbol, events.len());
                for e in events {
                    out.push_str(&format!(
                        "- [{}] {} ({}): {}\n",
                        e.created_at, e.r#type, e.id, e.message
                    ));
                }
                out
            }
            Err(e) => format!("Failed to get agent events: {e}"),
        }
    }
    /// Get details about a specific contract.
    #[tool(name = "get_contract")]
    async fn get_contract(&self, params: Parameters<GetContractParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let contract_id = &params.0.contract_id;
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
        match contracts_api::get_contract(&config, contract_id).await {
            Ok(response) => {
                let c = &response.data;
                let status = if c.fulfilled {
                    "FULFILLED"
                } else if c.accepted {
                    "ACCEPTED"
                } else {
                    "PENDING"
                };
                let mut out = format!(
                    "Contract: {}\nType: {:?}\nStatus: {}\nFaction: {}\nDeadline: {}\nPayment: {} on accept, {} on fulfill",
                    c.id,
                    c.r#type,
                    status,
                    c.faction_symbol,
                    c.terms.deadline,
                    c.terms.payment.on_accepted,
                    c.terms.payment.on_fulfilled,
                );
                if let Some(deliver) = &c.terms.deliver {
                    out.push_str("\nDelivery:");
                    for d in deliver {
                        out.push_str(&format!(
                            "\n  {} {}/{} to {}",
                            d.trade_symbol,
                            d.units_fulfilled,
                            d.units_required,
                            d.destination_symbol
                        ));
                    }
                }
                out
            }
            Err(e) => format!("Failed to get contract: {e}"),
        }
    }
    /// Get details about a specific faction.
    #[tool(name = "get_faction")]
    async fn get_faction(&self, params: Parameters<GetFactionParams>) -> String {
        let symbol = params.0.symbol.to_uppercase();
        let faction_symbol = &params.0.faction_symbol;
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
        match factions_api::get_faction(&config, faction_symbol).await {
            Ok(response) => {
                let f = &response.data;
                let trait_names: Vec<&str> = f.traits.iter().map(|t| t.name.as_str()).collect();
                format!(
                    "Faction: {:?} ({})\n{}\nHQ: {}\nRecruiting: {}\nTraits: {}",
                    f.symbol,
                    f.name,
                    f.description,
                    f.headquarters.as_deref().unwrap_or("N/A"),
                    f.is_recruiting,
                    trait_names.join(", "),
                )
            }
            Err(e) => format!("Failed to get faction: {e}"),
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
    let token = std::env::var("TOKEN").expect("TOKEN must be set in .env or environment");
    let db_path = std::env::var("DATABASE_PATH").unwrap_or_else(|_| "spacetraders.db".into());

    let db = init_db(&db_path)?;
    let server = SpaceTradersServer::new(token, db);
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    let service = rmcp::ServiceExt::serve(server, (stdin, stdout)).await?;
    service.waiting().await?;

    Ok(())
}
