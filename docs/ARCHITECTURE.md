# Architecture Document: KB Pipeline MCP Server

## Overview

The KB Pipeline MCP Server is a local Model Context Protocol server that provides Claude Desktop with tools to manage a multi-stage knowledge base curation pipeline. It enables AI agents to coordinate research collection, quality vetting, and content refinement through a structured workflow with enforced quality gates.

## System Context

```
┌─────────────────────────────────────────────────────────────────┐
│                        User's Machine                           │
│                                                                 │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │                    Claude Desktop                         │  │
│  │                                                          │  │
│  │  User ←→ Claude ←→ MCP Client                           │  │
│  │                         │                                │  │
│  └─────────────────────────┼────────────────────────────────┘  │
│                            │ stdio (JSON-RPC)                   │
│                            ▼                                    │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │              KB Pipeline MCP Server                       │  │
│  │                                                          │  │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────────┐  │  │
│  │  │    Tool     │  │  Resource   │  │     State       │  │  │
│  │  │  Handlers   │  │  Providers  │  │    Machine      │  │  │
│  │  └──────┬──────┘  └──────┬──────┘  └────────┬────────┘  │  │
│  │         │                │                   │           │  │
│  │         └────────────────┼───────────────────┘           │  │
│  │                          ▼                               │  │
│  │                 ┌─────────────────┐                      │  │
│  │                 │   Data Layer    │                      │  │
│  │                 │  (SQLite + FS)  │                      │  │
│  │                 └────────┬────────┘                      │  │
│  └──────────────────────────┼───────────────────────────────┘  │
│                             │                                   │
│                             ▼                                   │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │                 ~/knowledge-base/                         │  │
│  │  ├── registry.db        (SQLite database)                │  │
│  │  ├── raw/               (Research outputs)               │  │
│  │  ├── vetted/            (Verified content)               │  │
│  │  └── published/         (Final artifacts)                │  │
│  └──────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────┘
```

## Core Components

### 1. MCP Protocol Layer

Handles JSON-RPC communication over stdio with Claude Desktop. Implements the Model Context Protocol specification for:

- **Tools**: Executable functions Claude can invoke (e.g., `kb_create_item`, `kb_complete_research`)
- - **Resources**: Read-only data Claude can reference (e.g., `kb://registry`, `kb://published`)
  - - **Protocol lifecycle**: Initialize, list capabilities, handle requests
   
    - ### 2. Tool Handlers
   
    - Five categories of tools organized by domain:
   
    - **Registry Management**: CRUD operations for knowledge base items. Create topics, update metadata, list and filter items, retrieve item details with associated files.
   
    - **State Transitions**: Workflow progression tools. Each stage (research, vetting, refinement) has start and complete operations. Transitions enforce the state machine rules and quality gates.
   
    - **File Management**: Read and write operations for markdown files in the knowledge base. Enforces folder permissions based on item state (e.g., can only write to `raw/` during research phase).
   
    - **Pipeline Operations**: Cross-cutting concerns. Get overall pipeline status, find next available work item, bulk operations for batch processing.
   
    - **Search and Query**: Full-text search across knowledge base content. Find related items by topic or tags. Support for building cross-references.
   
    - ### 3. State Machine
   
    - Enforces valid workflow transitions:
   
    - ```
      research-needed
             │
             ▼
      research-in-progress ←──────────────────┐
             │                                 │
             ▼                                 │
      research-complete                        │
             │                                 │
             ▼                                 │
      vetting-in-progress ─────────────────────┤
             │                                 │
             ├─── rejected (terminal)          │
             │                                 │
             ├─── needs-more-research ─────────┘
             │
             ▼
      vetting-complete
             │
             ▼
      refinement-in-progress
             │
             ▼
      published (terminal)
      ```

      Each transition validates:
      - Current state allows the transition
      - - Quality gates are satisfied
        - - Required data is present
         
          - ### 4. Quality Gates
         
          - Configurable checkpoints between stages:
         
          - **Research → Vetting**:
          - - Minimum 2 sources collected
            - - All sources have documented URLs
              - - Raw material files exist
               
                - **Vetting → Refinement**:
                - - Confidence score ≥ 70%
                  - - Provenance verified for all sources
                    - - No unresolved contradictions flagged as blocking
                     
                      - **Refinement → Published**:
                      - - Summary and key principles extracted
                        - - Agent-consumable format generated
                          - - All required sections complete
                           
                            - ### 5. Data Layer
                           
                            - **SQLite Database** (`registry.db`):
                            - - `items` table: Core registry with state, metadata, timestamps
                              - - `sources` table: URL sources linked to items
                                - - `transitions` table: Audit log of all state changes
                                  - - `tags` table: Item categorization
                                   
                                    - **File System** (`~/knowledge-base/`):
                                    - - `raw/`: Research agent outputs, named `{item-id}-{slug}.md`
                                      - - `vetted/`: Vetting agent outputs with verification notes
                                        - - `published/`: Final refined content ready for consumption
                                          - - Files are associated with items by ID prefix in filename
                                           
                                            - ### 6. Configuration
                                           
                                            - Server configuration stored in `~/.kb-pipeline/config.toml`:
                                           
                                            - - Storage path location
                                              - - Quality gate thresholds
                                                - - Default source suggestions by topic type
                                                  - - Stale item threshold for alerting
                                                   
                                                    - ## Data Flow Examples
                                                   
                                                    - ### Creating and Researching a New Topic
                                                   
                                                    - 1. Claude calls `kb_create_item` with topic "Anthropic's agent patterns"
                                                      2. 2. Server generates ID "KB-001", inserts into database with state `research-needed`
                                                         3. 3. Claude calls `kb_start_research` for KB-001
                                                            4. 4. Server validates state, sets `assigned_to`, transitions to `research-in-progress`
                                                               5. 5. Claude performs research (outside the server), gathers sources
                                                                  6. 6. Claude calls `kb_complete_research` with sources and file contents
                                                                     7. 7. Server validates quality gate (≥2 sources with URLs)
                                                                        8. 8. Server writes files to `raw/`, updates sources, transitions to `research-complete`
                                                                           9. 9. Server returns success with next action "Ready for vetting"
                                                                             
                                                                              10. ### Handling Quality Gate Failure
                                                                             
                                                                              11. 1. Claude calls `kb_complete_vetting` with confidence score of 55%
                                                                                  2. 2. Server evaluates quality gate: 55% < 70% required
                                                                                     3. 3. Server returns `quality_gate_passed: false` with details
                                                                                        4. 4. Item remains in `vetting-in-progress` state
                                                                                           5. 5. Claude can add more verification, then retry, or recommend `needs-more-research`
                                                                                             
                                                                                              6. ## Error Handling
                                                                                             
                                                                                              7. All errors return structured responses with:
                                                                                              8. - Error code (e.g., `INVALID_STATE_TRANSITION`, `QUALITY_GATE_FAILED`)
                                                                                                 - - Human-readable message
                                                                                                   - - Current item state for recovery
                                                                                                     - - Suggested remediation actions
                                                                                                      
                                                                                                       - The server never panics on invalid input—all tool calls return either success or a structured error.
                                                                                                      
                                                                                                       - ## Concurrency Model
                                                                                                      
                                                                                                       - The server processes one request at a time (single-threaded JSON-RPC over stdio). This is appropriate because:
                                                                                                       - - Claude Desktop sends requests sequentially within a conversation
                                                                                                         - - SQLite handles concurrent reads safely
                                                                                                           - - The `assigned_to` field provides advisory locking for multi-session awareness
                                                                                                            
                                                                                                             - For future multi-agent scenarios, the `assigned_to` field prevents two sessions from working on the same item simultaneously.
                                                                                                            
                                                                                                             - ## Security Considerations
                                                                                                            
                                                                                                             - - **Local only**: No network exposure, stdio communication only
                                                                                                               - - **File system scoped**: All operations confined to configured storage path
                                                                                                                 - - **No credential storage**: Server doesn't store API keys or secrets
                                                                                                                   - - **Audit trail**: All state transitions logged for accountability
                                                                                                                    
                                                                                                                     - ## Extensibility Points
                                                                                                                    
                                                                                                                     - - **Custom quality gates**: Configuration-driven, can add new gate types
                                                                                                                       - - **Additional states**: State machine can be extended for new workflow stages
                                                                                                                         - - **Search backends**: Can swap SQLite FTS for tantivy or other engines
                                                                                                                           - - **Export formats**: Published content can generate multiple output formats
