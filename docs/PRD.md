# Product Requirements Document: KB Pipeline MCP Server

## Problem Statement

Building a high-quality knowledge base about AI agent best practices requires systematic collection, verification, and refinement of information from multiple sources. Currently, this process is manual and fragmented:

- Research happens in ad-hoc conversations without persistent tracking
- - No structured handoff between research, verification, and synthesis stages
  - - Quality varies because there are no enforced gates or checklists
    - - Progress is difficult to track across multiple topics
      - - Knowledge gets lost in conversation history rather than accumulated
       
        - ## Solution
       
        - An MCP server that provides Claude Desktop with tools to manage a structured knowledge base pipeline. This enables:
       
        - - Persistent registry of topics and their processing state
          - - Enforced workflow stages with quality gates
            - - Accumulated artifacts organized by processing stage
              - - Clear handoffs between specialized agent "modes" (research, vetting, refinement)
                - - Progress visibility across the entire knowledge base
                 
                  - ## Users
                 
                  - **Primary User**: David (and similar AI practitioners)
                  - - Building personal knowledge bases about AI development practices
                    - - Creating reference material for building their own agents
                      - - Want to leverage Claude for research while maintaining quality standards
                       
                        - **Secondary User**: Claude (the AI agent)
                        - - Needs structured tools to track multi-step work across conversations
                          - - Benefits from clear state and explicit instructions at each stage
                            - - Can work more autonomously with well-defined boundaries
                             
                              - ## User Stories
                             
                              - ### Topic Management
                             
                              - **As a user, I want to add topics to research** so that I can build a backlog of knowledge to collect.
                             
                              - **As a user, I want to see all topics and their current status** so that I can understand pipeline health and prioritize work.
                             
                              - **As a user, I want to tag and categorize topics** so that I can organize the knowledge base by theme.
                             
                              - ### Research Stage
                             
                              - **As a user, I want Claude to claim a topic for research** so that work is tracked and not duplicated.
                             
                              - **As a user, I want Claude to record sources with full attribution** so that provenance is maintained.
                             
                              - **As a user, I want research to require minimum source counts** so that coverage is adequate before proceeding.
                             
                              - **As a user, I want raw research saved as files** so that I can review them outside of Claude conversations.
                             
                              - ### Vetting Stage
                             
                              - **As a user, I want Claude to verify source authority** so that low-quality sources are flagged.
                             
                              - **As a user, I want Claude to check for contradictions between sources** so that conflicts are surfaced.
                             
                              - **As a user, I want a confidence score assigned** so that I can gauge reliability.
                             
                              - **As a user, I want vetting to require minimum confidence** so that unreliable content doesn't proceed.
                             
                              - ### Refinement Stage
                             
                              - **As a user, I want vetted content synthesized into actionable principles** so that the knowledge is usable.
                             
                              - **As a user, I want an agent-consumable format generated** so that I can use it in system prompts.
                             
                              - **As a user, I want cross-references to related topics** so that the knowledge base is interconnected.
                             
                              - ### Pipeline Operations
                             
                              - **As a user, I want to see pipeline statistics** so that I can identify bottlenecks.
                             
                              - **As a user, I want to find stale items** so that stuck work doesn't get forgotten.
                             
                              - **As a user, I want Claude to pick up the next available work** so that I don't have to manually assign tasks.
                             
                              - **As a user, I want to search across all content** so that I can find relevant existing knowledge.
                             
                              - ## Functional Requirements
                             
                              - ### FR-1: Registry Management
                             
                              - - FR-1.1: Create new items with topic, optional tags, and notes
                                - - FR-1.2: Generate unique sequential IDs (KB-001, KB-002, etc.)
                                  - - FR-1.3: List items with filtering by state, tags, and date range
                                    - - FR-1.4: Update item metadata (topic, tags, notes) without affecting state
                                      - - FR-1.5: Retrieve single item with full details including file list and history
                                       
                                        - ### FR-2: State Machine
                                       
                                        - - FR-2.1: Support states: research-needed, research-in-progress, research-complete, vetting-in-progress, vetting-complete, refinement-in-progress, published, rejected, needs-more-research
                                          - - FR-2.2: Validate all state transitions against allowed transitions graph
                                            - - FR-2.3: Record all transitions with timestamp, agent ID, and notes
                                              - - FR-2.4: Support rollback states (needs-more-research returns to research)
                                               
                                                - ### FR-3: Quality Gates
                                               
                                                - - FR-3.1: Research gate requires minimum source count (configurable, default 2)
                                                  - - FR-3.2: Research gate requires all sources have URLs
                                                    - - FR-3.3: Vetting gate requires minimum confidence score (configurable, default 70%)
                                                      - - FR-3.4: Vetting gate requires provenance verification for all sources
                                                        - - FR-3.5: Return detailed gate status on completion attempts
                                                         
                                                          - ### FR-4: File Management
                                                         
                                                          - - FR-4.1: Write files to appropriate folder based on current stage
                                                            - - FR-4.2: Enforce folder permissions (can't write to published/ during research)
                                                              - - FR-4.3: Read files from any folder
                                                                - - FR-4.4: List files filtered by item ID or folder
                                                                  - - FR-4.5: Associate files with items by ID prefix naming convention
                                                                   
                                                                    - ### FR-5: Source Tracking
                                                                   
                                                                    - - FR-5.1: Store source URL, title, type, author/org, dates
                                                                      - - FR-5.2: Support source types: blog, docs, paper, repo, video
                                                                        - - FR-5.3: Track authority score assigned during vetting
                                                                          - - FR-5.4: Maintain source-to-item associations
                                                                           
                                                                            - ### FR-6: Pipeline Operations
                                                                           
                                                                            - - FR-6.1: Return aggregate counts by state
                                                                              - - FR-6.2: Identify items stuck in a state beyond threshold (default 7 days)
                                                                                - - FR-6.3: Get next available work item for a given stage
                                                                                  - - FR-6.4: Bulk create multiple items at once
                                                                                    - - FR-6.5: Return recent activity feed
                                                                                     
                                                                                      - ### FR-7: Search
                                                                                     
                                                                                      - - FR-7.1: Full-text search across file contents
                                                                                        - - FR-7.2: Scope search by folder (raw, vetted, published)
                                                                                          - - FR-7.3: Return snippets with match context
                                                                                            - - FR-7.4: Find related items by shared tags or similar topics
                                                                                             
                                                                                              - ### FR-8: MCP Integration
                                                                                             
                                                                                              - - FR-8.1: Implement MCP tool interface for all operations
                                                                                                - - FR-8.2: Implement MCP resource interface for registry and published content
                                                                                                  - - FR-8.3: Communicate via stdio JSON-RPC
                                                                                                    - - FR-8.4: Return structured errors with codes and remediation hints
                                                                                                     
                                                                                                      - ## Non-Functional Requirements
                                                                                                     
                                                                                                      - ### NFR-1: Performance
                                                                                                     
                                                                                                      - - Server startup in under 500ms
                                                                                                        - - Tool response time under 100ms for typical operations
                                                                                                          - - Support registries up to 10,000 items without degradation
                                                                                                           
                                                                                                            - ### NFR-2: Reliability
                                                                                                           
                                                                                                            - - No data loss on server crash (SQLite transactions)
                                                                                                              - - Graceful handling of malformed requests
                                                                                                                - - Clear error messages for all failure modes
                                                                                                                 
                                                                                                                  - ### NFR-3: Usability
                                                                                                                 
                                                                                                                  - - Zero configuration required for basic operation
                                                                                                                    - - Sensible defaults for all settings
                                                                                                                      - - Self-documenting tool descriptions for Claude
                                                                                                                       
                                                                                                                        - ### NFR-4: Maintainability
                                                                                                                       
                                                                                                                        - - Configuration via TOML file, not code changes
                                                                                                                          - - Database migrations for schema updates
                                                                                                                            - - Structured logging for debugging
                                                                                                                             
                                                                                                                              - ### NFR-5: Portability
                                                                                                                             
                                                                                                                              - - Single binary distribution, no runtime dependencies
                                                                                                                                - - Support macOS (primary), Linux, Windows
                                                                                                                                  - - Standard file paths per platform conventions
                                                                                                                                   
                                                                                                                                    - ## Configuration Options
                                                                                                                                   
                                                                                                                                    - | Setting | Default | Description |
                                                                                                                                    - |---------|---------|-------------|
                                                                                                                                    - | storage_path | ~/knowledge-base | Root directory for all data |
                                                                                                                                    - | min_sources_for_vetting | 2 | Research quality gate threshold |
                                                                                                                                    - | min_confidence_for_refinement | 70 | Vetting quality gate threshold |
                                                                                                                                    - | stale_threshold_days | 7 | Days before item flagged as stale |
                                                                                                                                    - | log_level | info | Logging verbosity |
                                                                                                                                   
                                                                                                                                    - ## Out of Scope (v1)
                                                                                                                                   
                                                                                                                                    - - Web UI for browsing the knowledge base
                                                                                                                                      - - Multi-user access control
                                                                                                                                        - - Cloud sync or backup
                                                                                                                                          - - Automated source fetching (Claude does this via other tools)
                                                                                                                                            - - PDF or other binary file handling
                                                                                                                                              - - Version control integration (Git)
                                                                                                                                               
                                                                                                                                                - ## Success Metrics
                                                                                                                                               
                                                                                                                                                - - Pipeline completion rate: % of items reaching published state
                                                                                                                                                  - - Average time through pipeline per item
                                                                                                                                                    - - Quality gate pass rates at each stage
                                                                                                                                                      - - User-reported usefulness of published content
                                                                                                                                                       
                                                                                                                                                        - ## Dependencies
                                                                                                                                                       
                                                                                                                                                        - - Claude Desktop with MCP support
                                                                                                                                                          - - Rust toolchain for building
                                                                                                                                                            - - SQLite (bundled with binary)
                                                                                                                                                              - - File system access to home directory
