# Claude Code Project Guide

This is the KB Pipeline MCP Server - a Rust application that provides Claude Desktop with tools to manage a knowledge base curation pipeline.

## Project Overview

This MCP server helps users systematically collect, verify, and refine information about AI agent best practices through a structured workflow:

1. **Research** - Collect sources and raw information
2. **Vetting** - Verify sources and assign confidence scores
3. **Refinement** - Synthesize into publishable content

## Build & Test Commands

```bash
# Build the project
cargo build

# Run tests
cargo test

# Build release binary
cargo build --release

# Run the server (for testing, not needed for Claude Desktop)
cargo run

# Initialize storage directories
cargo run -- init

# Debug mode
cargo run -- --debug serve
```

## Project Structure

```
src/
├── main.rs           # CLI entry point with clap
├── config/mod.rs     # Configuration loading (TOML)
├── db/
│   ├── mod.rs
│   ├── migrations.rs # SQLite schema
│   └── repository.rs # Data access layer
├── domain/
│   ├── mod.rs
│   ├── state.rs      # State machine (ItemState enum)
│   ├── item.rs       # Item, Source types
│   └── error.rs      # DomainError types
├── mcp/
│   ├── mod.rs
│   ├── types.rs      # JSON-RPC types
│   ├── protocol.rs   # Tool/resource definitions
│   └── server.rs     # MCP server loop
└── tools/
    ├── mod.rs        # Tool dispatch
    ├── registry.rs   # CRUD tools
    ├── transitions.rs# State transition tools
    ├── files.rs      # File management
    ├── pipeline.rs   # Status tools
    └── search.rs     # Search tools
```

## Key Concepts

### State Machine
Items flow through: `research-needed` → `research-in-progress` → `research-complete` → `vetting-in-progress` → `vetting-complete` → `refinement-in-progress` → `published`

Alternate paths: `rejected` (terminal), `needs-more-research` (loops back)

### Quality Gates
- Research completion requires ≥2 sources with URLs
- Vetting approval requires confidence ≥70%

### Storage
- Database: `~/knowledge-base/registry.db`
- Files: `~/knowledge-base/{raw,vetted,published}/`

## MCP Integration

The server communicates via JSON-RPC over stdio. Key methods:
- `initialize` / `initialized` - Handshake
- `tools/list` / `tools/call` - Tool operations
- `resources/list` / `resources/read` - Resource access

## Adding New Tools

1. Add tool definition in `src/mcp/protocol.rs` (`create_tools_list()`)
2. Create handler function in appropriate `src/tools/*.rs` file
3. Add dispatch case in `src/tools/mod.rs` (`dispatch_tool()`)

## Configuration

Config file: `~/.kb-pipeline/config.toml`

Key settings:
- `storage_path` - Where files are stored
- `min_sources_for_vetting` - Quality gate threshold
- `min_confidence_for_refinement` - Quality gate threshold

## Dependencies

Core dependencies:
- `tokio` - Async runtime
- `serde` / `serde_json` - JSON handling
- `rusqlite` (bundled) - SQLite database
- `clap` - CLI parsing
- `tracing` - Logging
