use serde_json::json;

use super::types::*;

/// MCP Protocol version we support
pub const PROTOCOL_VERSION: &str = "2024-11-05";

/// Server name
pub const SERVER_NAME: &str = "kb-pipeline-server";

/// Server version (from Cargo.toml)
pub const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Create the initialize result
pub fn create_initialize_result() -> InitializeResult {
    InitializeResult {
        protocol_version: PROTOCOL_VERSION.to_string(),
        capabilities: ServerCapabilities {
            tools: Some(ToolsCapability { list_changed: None }),
            resources: Some(ResourcesCapability {
                subscribe: None,
                list_changed: None,
            }),
        },
        server_info: ServerInfo {
            name: SERVER_NAME.to_string(),
            version: SERVER_VERSION.to_string(),
        },
    }
}

/// Create tool definitions for all available tools
pub fn create_tools_list() -> Vec<Tool> {
    vec![
        // Registry tools
        Tool {
            name: "kb_create_item".to_string(),
            description: "Create a new knowledge base item. The item starts in 'research-needed' state.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "topic": {
                        "type": "string",
                        "description": "The topic to research"
                    },
                    "tags": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Optional tags for categorization"
                    },
                    "notes": {
                        "type": "string",
                        "description": "Optional initial notes"
                    }
                },
                "required": ["topic"]
            }),
        },
        Tool {
            name: "kb_list_items".to_string(),
            description: "List knowledge base items with optional filters.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "state": {
                        "type": "string",
                        "enum": ["research-needed", "research-in-progress", "research-complete",
                                 "vetting-in-progress", "vetting-complete", "refinement-in-progress",
                                 "published", "rejected", "needs-more-research"],
                        "description": "Filter by state"
                    },
                    "tag": {
                        "type": "string",
                        "description": "Filter by tag"
                    },
                    "limit": {
                        "type": "integer",
                        "description": "Maximum number of items to return"
                    },
                    "offset": {
                        "type": "integer",
                        "description": "Number of items to skip"
                    }
                }
            }),
        },
        Tool {
            name: "kb_get_item".to_string(),
            description: "Get full details of a knowledge base item including sources, files, and history.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "id": {
                        "type": "string",
                        "description": "Item ID (e.g., 'KB-001')"
                    }
                },
                "required": ["id"]
            }),
        },
        Tool {
            name: "kb_update_item".to_string(),
            description: "Update an item's metadata (topic, tags, notes). Does not change state.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "id": {
                        "type": "string",
                        "description": "Item ID"
                    },
                    "topic": {
                        "type": "string",
                        "description": "New topic"
                    },
                    "tags": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "New tags (replaces existing)"
                    },
                    "notes": {
                        "type": "string",
                        "description": "New notes"
                    }
                },
                "required": ["id"]
            }),
        },
        // Transition tools
        Tool {
            name: "kb_start_research".to_string(),
            description: "Claim an item and start research. Moves from 'research-needed' or 'needs-more-research' to 'research-in-progress'.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "id": {
                        "type": "string",
                        "description": "Item ID"
                    },
                    "agent_id": {
                        "type": "string",
                        "description": "Identifier for the agent claiming this work"
                    }
                },
                "required": ["id"]
            }),
        },
        Tool {
            name: "kb_complete_research".to_string(),
            description: "Complete research on an item. Requires at least 2 sources with URLs. Moves to 'research-complete'.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "id": {
                        "type": "string",
                        "description": "Item ID"
                    },
                    "sources": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "url": { "type": "string" },
                                "title": { "type": "string" },
                                "source_type": {
                                    "type": "string",
                                    "enum": ["blog", "docs", "paper", "repo", "video", "other"]
                                },
                                "author_org": { "type": "string" },
                                "published_date": { "type": "string", "description": "YYYY-MM-DD format" },
                                "notes": { "type": "string" }
                            },
                            "required": ["url", "title"]
                        },
                        "description": "Sources collected during research"
                    },
                    "file_content": {
                        "type": "string",
                        "description": "Markdown content for the research output file"
                    },
                    "notes": {
                        "type": "string",
                        "description": "Notes about the research completion"
                    }
                },
                "required": ["id", "sources", "file_content"]
            }),
        },
        Tool {
            name: "kb_start_vetting".to_string(),
            description: "Claim an item and start vetting. Moves from 'research-complete' to 'vetting-in-progress'.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "id": {
                        "type": "string",
                        "description": "Item ID"
                    },
                    "agent_id": {
                        "type": "string",
                        "description": "Identifier for the agent claiming this work"
                    }
                },
                "required": ["id"]
            }),
        },
        Tool {
            name: "kb_complete_vetting".to_string(),
            description: "Complete vetting on an item. Set confidence score and optionally reject or request more research.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "id": {
                        "type": "string",
                        "description": "Item ID"
                    },
                    "confidence_score": {
                        "type": "integer",
                        "minimum": 0,
                        "maximum": 100,
                        "description": "Confidence score (0-100). Must be >= 70 to proceed to refinement."
                    },
                    "source_authority_scores": {
                        "type": "object",
                        "additionalProperties": { "type": "integer" },
                        "description": "Map of source ID to authority score (0-100)"
                    },
                    "outcome": {
                        "type": "string",
                        "enum": ["approved", "rejected", "needs-more-research"],
                        "description": "Vetting outcome. 'approved' requires confidence >= 70."
                    },
                    "file_content": {
                        "type": "string",
                        "description": "Markdown content for the vetting output file"
                    },
                    "notes": {
                        "type": "string",
                        "description": "Notes about the vetting"
                    }
                },
                "required": ["id", "confidence_score", "outcome"]
            }),
        },
        Tool {
            name: "kb_start_refinement".to_string(),
            description: "Claim an item and start refinement. Moves from 'vetting-complete' to 'refinement-in-progress'.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "id": {
                        "type": "string",
                        "description": "Item ID"
                    },
                    "agent_id": {
                        "type": "string",
                        "description": "Identifier for the agent claiming this work"
                    }
                },
                "required": ["id"]
            }),
        },
        Tool {
            name: "kb_complete_refinement".to_string(),
            description: "Complete refinement and publish the item. Moves to 'published'.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "id": {
                        "type": "string",
                        "description": "Item ID"
                    },
                    "file_content": {
                        "type": "string",
                        "description": "Final markdown content for the published entry"
                    },
                    "notes": {
                        "type": "string",
                        "description": "Notes about the refinement"
                    }
                },
                "required": ["id", "file_content"]
            }),
        },
        // File tools
        Tool {
            name: "kb_read_file".to_string(),
            description: "Read a markdown file from the knowledge base.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "File path relative to storage root (e.g., 'raw/kb-001-topic.md')"
                    }
                },
                "required": ["path"]
            }),
        },
        Tool {
            name: "kb_write_file".to_string(),
            description: "Write a markdown file to the knowledge base. Folder must match item's current stage.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "item_id": {
                        "type": "string",
                        "description": "Item ID this file belongs to"
                    },
                    "folder": {
                        "type": "string",
                        "enum": ["raw", "vetted", "published"],
                        "description": "Target folder"
                    },
                    "filename": {
                        "type": "string",
                        "description": "Filename (without folder prefix)"
                    },
                    "content": {
                        "type": "string",
                        "description": "File content"
                    }
                },
                "required": ["item_id", "folder", "filename", "content"]
            }),
        },
        Tool {
            name: "kb_list_files".to_string(),
            description: "List files in the knowledge base, optionally filtered by item or folder.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "item_id": {
                        "type": "string",
                        "description": "Filter by item ID"
                    },
                    "folder": {
                        "type": "string",
                        "enum": ["raw", "vetted", "published"],
                        "description": "Filter by folder"
                    }
                }
            }),
        },
        // Pipeline tools
        Tool {
            name: "kb_get_pipeline_status".to_string(),
            description: "Get overall pipeline status including counts by state and stale items.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {}
            }),
        },
        Tool {
            name: "kb_get_next_work".to_string(),
            description: "Get the next available work item for a given stage.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "stage": {
                        "type": "string",
                        "enum": ["research", "vetting", "refinement"],
                        "description": "Which stage to find work for"
                    }
                },
                "required": ["stage"]
            }),
        },
        // Search tools
        Tool {
            name: "kb_search".to_string(),
            description: "Full-text search across knowledge base items.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "Search query"
                    }
                },
                "required": ["query"]
            }),
        },
        Tool {
            name: "kb_get_related_items".to_string(),
            description: "Find items related to a given item by shared tags.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "id": {
                        "type": "string",
                        "description": "Item ID to find related items for"
                    },
                    "limit": {
                        "type": "integer",
                        "description": "Maximum number of related items to return"
                    }
                },
                "required": ["id"]
            }),
        },
    ]
}

/// Create resource definitions
pub fn create_resources_list() -> Vec<Resource> {
    vec![
        Resource {
            uri: "kb://registry".to_string(),
            name: "Registry".to_string(),
            description: Some("Current knowledge base registry as a markdown table".to_string()),
            mime_type: Some("text/markdown".to_string()),
        },
        Resource {
            uri: "kb://published".to_string(),
            name: "Published Index".to_string(),
            description: Some("Index of all published knowledge base entries".to_string()),
            mime_type: Some("text/markdown".to_string()),
        },
        Resource {
            uri: "kb://templates/research".to_string(),
            name: "Research Template".to_string(),
            description: Some("Template for research output format".to_string()),
            mime_type: Some("text/markdown".to_string()),
        },
        Resource {
            uri: "kb://templates/vetting".to_string(),
            name: "Vetting Template".to_string(),
            description: Some("Vetting checklist template".to_string()),
            mime_type: Some("text/markdown".to_string()),
        },
        Resource {
            uri: "kb://templates/refinement".to_string(),
            name: "Refinement Template".to_string(),
            description: Some("Refinement output template".to_string()),
            mime_type: Some("text/markdown".to_string()),
        },
    ]
}

/// Research template content
pub fn research_template() -> &'static str {
    r#"# Research: {TOPIC}

## Summary
[Brief summary of findings]

## Key Sources

### Source 1: {TITLE}
- **URL**: {URL}
- **Type**: {TYPE}
- **Author/Org**: {AUTHOR}
- **Key Points**:
  - Point 1
  - Point 2

### Source 2: {TITLE}
- **URL**: {URL}
- **Type**: {TYPE}
- **Author/Org**: {AUTHOR}
- **Key Points**:
  - Point 1
  - Point 2

## Raw Notes
[Detailed notes from research]

## Questions for Vetting
- [ ] Question 1
- [ ] Question 2

## Potential Contradictions
[Note any conflicts between sources]
"#
}

/// Vetting template content
pub fn vetting_template() -> &'static str {
    r#"# Vetting Report: {TOPIC}

## Source Verification

### Source 1: {TITLE}
- **Authority Score**: {SCORE}/100
- **Verified**: [ ] Yes / [ ] No
- **Notes**:

### Source 2: {TITLE}
- **Authority Score**: {SCORE}/100
- **Verified**: [ ] Yes / [ ] No
- **Notes**:

## Consistency Check
- [ ] Sources are consistent with each other
- [ ] No contradictions identified
- [ ] Information is current (not outdated)

## Quality Assessment
- **Confidence Score**: {CONFIDENCE}/100
- **Recommendation**: [Approve / Reject / Needs More Research]

## Vetting Notes
[Additional notes from vetting process]

## Issues Found
[List any issues that need addressing]
"#
}

/// Refinement template content
pub fn refinement_template() -> &'static str {
    r#"# {TOPIC}

## Overview
[Concise summary for quick reference]

## Key Principles
1. **Principle 1**: Description
2. **Principle 2**: Description
3. **Principle 3**: Description

## Detailed Guidance

### Section 1
[Detailed content]

### Section 2
[Detailed content]

## Examples
[Practical examples if applicable]

## Common Pitfalls
- Pitfall 1
- Pitfall 2

## Related Topics
- [Related Topic 1](kb://item/{ID})
- [Related Topic 2](kb://item/{ID})

## Sources
- [Source 1]({URL})
- [Source 2]({URL})

---
*Confidence: {CONFIDENCE}% | Last Updated: {DATE}*
"#
}
