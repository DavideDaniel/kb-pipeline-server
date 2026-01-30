# KB Pipeline MCP Server

An MCP (Model Context Protocol) server for managing a knowledge base curation pipeline. This server enables Claude Desktop to systematically collect, verify, and refine information through a structured workflow with quality gates.

## Features

- **Multi-stage pipeline**: Research → Vetting → Refinement → Published
- **Quality gates**: Enforced minimum sources, confidence scores, and provenance verification
- **State machine**: Validates all transitions with audit trail
- **File management**: Organized storage by processing stage (raw, vetted, published)
- **Full-text search**: Find and relate knowledge base items
- **MCP integration**: Tools and resources for Claude Desktop

## Quick Start

### Prerequisites

- Rust toolchain (1.70+)
- Claude Desktop with MCP support

### Installation

```bash
# Clone and build
git clone <repository-url>
cd kb-pipeline-server
cargo build --release

# Initialize storage
./target/release/kb-pipeline-server init

# Or use the setup script on a fresh machine
./scripts/setup.sh
```

### Claude Desktop Configuration

Add to your Claude Desktop MCP configuration (`~/Library/Application Support/Claude/claude_desktop_config.json` on macOS):

```json
{
  "mcpServers": {
    "kb-pipeline": {
      "command": "/path/to/kb-pipeline-server",
      "args": []
    }
  }
}
```

Restart Claude Desktop after updating the configuration.

## Usage

### Pipeline States

Items progress through these states:

```
research-needed → research-in-progress → research-complete
                                              ↓
                                        vetting-in-progress
                                        ↙     ↓     ↘
                          needs-more-research  |   rejected
                                (→ back)       ↓
                                        vetting-complete
                                              ↓
                                  refinement-in-progress
                                              ↓
                                          published
```

### Quality Gates

- **Research → Vetting**: Minimum 2 sources with URLs
- **Vetting → Refinement**: Confidence score ≥ 70%, provenance verified

### Available Tools

#### Registry Management
- `kb_create_item` - Create a new topic for research
- `kb_list_items` - List items with filters
- `kb_get_item` - Get full item details
- `kb_update_item` - Update metadata

#### State Transitions
- `kb_start_research` - Claim item for research
- `kb_complete_research` - Submit sources and research file
- `kb_start_vetting` - Claim item for vetting
- `kb_complete_vetting` - Submit vetting results
- `kb_start_refinement` - Claim item for refinement
- `kb_complete_refinement` - Publish final content

#### File Management
- `kb_read_file` - Read markdown file
- `kb_write_file` - Write file to appropriate folder
- `kb_list_files` - List files by item or folder

#### Pipeline Operations
- `kb_get_pipeline_status` - Get counts and stale items
- `kb_get_next_work` - Find next available work

#### Search
- `kb_search` - Full-text search
- `kb_get_related_items` - Find related items by tags

### Available Resources

- `kb://registry` - Registry as markdown table
- `kb://published` - Index of published entries
- `kb://item/{id}` - Full item details
- `kb://templates/research` - Research template
- `kb://templates/vetting` - Vetting template
- `kb://templates/refinement` - Refinement template

## Configuration

Configuration file: `~/.kb-pipeline/config.toml`

```toml
# Root directory for all knowledge base data
storage_path = "~/knowledge-base"

# Minimum sources required to complete research
min_sources_for_vetting = 2

# Minimum confidence score (0-100) for vetting approval
min_confidence_for_refinement = 70

# Days before an item is flagged as stale
stale_threshold_days = 7

# Logging level
log_level = "info"
```

## Storage Layout

```
~/knowledge-base/
├── registry.db          # SQLite database
├── raw/                 # Research outputs
│   └── kb-001-topic.md
├── vetted/              # Verified content
│   └── kb-001-topic-vetting.md
└── published/           # Final artifacts
    └── kb-001-topic.md
```

## CLI Commands

```bash
# Run the MCP server (default)
kb-pipeline-server serve

# Initialize configuration and storage
kb-pipeline-server init

# Show current configuration
kb-pipeline-server show-config

# Print default configuration
kb-pipeline-server default-config

# Enable debug logging
kb-pipeline-server --debug serve
```

## Development

```bash
# Build
cargo build

# Run tests
cargo test

# Build release
cargo build --release

# Run with debug logging
RUST_LOG=debug cargo run
```

## Example Workflow

1. **Create a topic**:
   ```
   Claude: kb_create_item(topic: "Anthropic's agent patterns", tags: ["agents", "best-practices"])
   ```

2. **Start research**:
   ```
   Claude: kb_start_research(id: "KB-001")
   ```

3. **Complete research** with sources:
   ```
   Claude: kb_complete_research(
     id: "KB-001",
     sources: [
       {url: "https://...", title: "Building Agents", source_type: "docs"},
       {url: "https://...", title: "Agent Patterns", source_type: "blog"}
     ],
     file_content: "# Research: Anthropic's Agent Patterns\n..."
   )
   ```

4. **Start and complete vetting**:
   ```
   Claude: kb_start_vetting(id: "KB-001")
   Claude: kb_complete_vetting(
     id: "KB-001",
     confidence_score: 85,
     outcome: "approved",
     file_content: "# Vetting Report\n..."
   )
   ```

5. **Refine and publish**:
   ```
   Claude: kb_start_refinement(id: "KB-001")
   Claude: kb_complete_refinement(
     id: "KB-001",
     file_content: "# Anthropic's Agent Patterns\n\n## Overview\n..."
   )
   ```

## License

MIT
