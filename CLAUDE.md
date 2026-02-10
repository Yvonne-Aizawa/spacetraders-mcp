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

There are no tests or linter configured.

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
- Agent tokens returned from registration are stored in `spacetraders.db` (SQLite)
- Per-agent API calls look up the agent's token from the database

**Generated client (`out/rust/`):**
- `src/apis/` — API modules: `accounts_api`, `agents_api`, `contracts_api`, `data_api`, `factions_api`, `fleet_api`, `global_api`, `systems_api`
- `src/models/` — 202 data model structs
- All API functions are async, take a `&Configuration` and return `Result<ResponseModel, Error<ErrorType>>`
- `Configuration::default()` points to `https://api.spacetraders.io/v2`; set `bearer_access_token` for authenticated endpoints
- Generated models derive `Serialize`/`Deserialize` but not `JsonSchema`, so MCP tool parameter structs must be defined separately in `main.rs`
