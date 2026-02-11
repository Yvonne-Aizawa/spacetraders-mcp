# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

An MCP (Model Context Protocol) server that exposes SpaceTraders API operations as tools for AI agents. Built with Rust using the `rmcp` framework.

## Build & Run Commands

```bash
# Build the MCP server
cargo build

# Run the MCP server (communicates via stdio)
cargo run

# Regenerate the SpaceTraders API client from OpenAPI spec
./build.sh
```

There are no tests or linter configured. Rust edition is 2024.

## Architecture

**Workspace layout:**
- `mcp/` — The MCP server implementation (all custom code is in `mcp/src/main.rs`)
- `out/rust/` — Auto-generated Rust client from `api.yaml` using OpenAPI Generator. Do not edit manually; regenerate with `./build.sh`.
- `api.yaml` — SpaceTraders API v2.3.0 OpenAPI specification

**MCP server (`mcp/src/main.rs`):**
- `SpaceTradersServer` struct holds a `ToolRouter`, the account token, and an `Arc<Mutex<Connection>>` for SQLite
- Tools are defined with `#[rmcp::tool_router]` and `#[tool]` macros on the impl block
- `#[rmcp::tool_handler]` on the `ServerHandler` impl wires tool routing to the MCP protocol
- `ServerCapabilities::builder().enable_tools().build()` must be set in `get_info()` or tools won't be advertised
- Parameter structs need `Deserialize`, `Serialize`, and `schemars::JsonSchema` derives
- Tool functions take `Parameters<T>` and return `String`

**Data flow:**
- `.env` at project root contains `TOKEN` (account-level bearer token for registration)
- `DATABASE_PATH` env var (defaults to `spacetraders.db`) configures the SQLite database path
- Agent tokens returned from registration are stored in SQLite (`agents` table: `symbol`, `token`)
- Per-agent API calls look up the agent's token from the database
- Every tool that requires authentication takes a `symbol` param, looks up the token, and builds a `Configuration` with `bearer_access_token`

**Generated client (`out/rust/`):**
- `src/apis/` — API modules: `accounts_api`, `agents_api`, `contracts_api`, `data_api`, `factions_api`, `fleet_api`, `global_api`, `systems_api`
- `src/models/` — 202 data model structs
- All API functions are async, take a `&Configuration` and return `Result<ResponseModel, Error<ErrorType>>`
- `Configuration::default()` points to `https://api.spacetraders.io/v2`; set `bearer_access_token` for authenticated endpoints
- Generated models derive `Serialize`/`Deserialize` but not `JsonSchema`, so MCP tool parameter structs must be defined separately in `main.rs`

## Adding a New Tool

Each tool follows a consistent pattern in `mcp/src/main.rs`:
1. Define a parameter struct at the top of the file with `#[derive(Debug, Deserialize, Serialize, JsonSchema)]` — include a `symbol: String` field for agent auth, plus any tool-specific fields with doc comments (these become the tool's schema descriptions)
2. Add a method to the `#[rmcp::tool_router] impl SpaceTradersServer` block with `#[tool(name = "tool_name")]` — the method's doc comment becomes the tool description
3. Inside the method: uppercase `symbol`, look up token from SQLite, build `Configuration`, call the generated API function, format the response as a human-readable `String`
4. For enum-like string params (e.g. `TradeSymbol`, `ShipType`, `FlightMode`), parse with `serde_json::from_value(serde_json::json!(str))` to convert from the user's string input to the generated enum type
5. For paginated endpoints, loop with `page` increments until `(page * limit) >= total`
