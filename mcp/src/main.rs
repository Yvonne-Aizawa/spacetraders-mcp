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
    DeliverContractRequest, FactionSymbol, JettisonRequest, NavigateShipRequest,
    PurchaseShipRequest, RegisterRequest, SellCargoRequest, ShipType, TradeSymbol,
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
