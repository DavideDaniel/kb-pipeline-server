use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::sync::Arc;
use tracing::{debug, error, info, warn};

use crate::config::Config;
use crate::db::Repository;
use crate::tools;

use super::protocol::{
    create_initialize_result, create_resources_list, create_tools_list, refinement_template,
    research_template, vetting_template,
};
use super::types::*;

/// MCP Server that handles JSON-RPC communication over stdio
pub struct McpServer {
    repo: Arc<Repository>,
    initialized: bool,
}

impl McpServer {
    /// Create a new MCP server with the given configuration
    pub fn new(config: Config) -> anyhow::Result<Self> {
        let repo = Repository::new(config)?;
        Ok(McpServer {
            repo: Arc::new(repo),
            initialized: false,
        })
    }

    /// Run the server, processing requests from stdin and writing responses to stdout
    pub fn run(&mut self) -> anyhow::Result<()> {
        let stdin = std::io::stdin();
        let mut stdout = std::io::stdout();
        let reader = BufReader::new(stdin.lock());

        info!("KB Pipeline MCP Server starting...");

        for line in reader.lines() {
            let line = match line {
                Ok(l) => l,
                Err(e) => {
                    error!("Failed to read line: {}", e);
                    continue;
                }
            };

            if line.is_empty() {
                continue;
            }

            debug!("Received: {}", line);

            let response = self.handle_request(&line);

            if let Some(response) = response {
                let response_str = serde_json::to_string(&response)?;
                debug!("Sending: {}", response_str);
                writeln!(stdout, "{}", response_str)?;
                stdout.flush()?;
            }
        }

        info!("Server shutting down");
        Ok(())
    }

    /// Handle a single JSON-RPC request
    fn handle_request(&mut self, input: &str) -> Option<JsonRpcResponse> {
        // Parse the request
        let request: JsonRpcRequest = match serde_json::from_str(input) {
            Ok(r) => r,
            Err(e) => {
                error!("Failed to parse request: {}", e);
                return Some(JsonRpcResponse::error(
                    None,
                    PARSE_ERROR,
                    format!("Parse error: {}", e),
                    None,
                ));
            }
        };

        debug!("Handling method: {}", request.method);

        // Handle the method
        let result = match request.method.as_str() {
            "initialize" => self.handle_initialize(request.params),
            "initialized" => {
                // Notification, no response needed
                self.initialized = true;
                info!("Server initialized");
                return None;
            }
            "shutdown" => {
                info!("Shutdown requested");
                Ok(json!(null))
            }
            "tools/list" => self.handle_tools_list(),
            "tools/call" => self.handle_tools_call(request.params),
            "resources/list" => self.handle_resources_list(),
            "resources/read" => self.handle_resources_read(request.params),
            "ping" => Ok(json!({})),
            _ => {
                warn!("Unknown method: {}", request.method);
                Err((
                    METHOD_NOT_FOUND,
                    format!("Method not found: {}", request.method),
                ))
            }
        };

        Some(match result {
            Ok(result) => JsonRpcResponse::success(request.id, result),
            Err((code, message)) => JsonRpcResponse::error(request.id, code, message, None),
        })
    }

    fn handle_initialize(&mut self, params: Option<Value>) -> Result<Value, (i32, String)> {
        if let Some(params) = params {
            if let Ok(init_params) = serde_json::from_value::<InitializeParams>(params) {
                info!(
                    "Client: {} v{}, Protocol: {}",
                    init_params.client_info.name,
                    init_params.client_info.version,
                    init_params.protocol_version
                );
            }
        }

        let result = create_initialize_result();
        serde_json::to_value(result).map_err(|e| (INTERNAL_ERROR, e.to_string()))
    }

    fn handle_tools_list(&self) -> Result<Value, (i32, String)> {
        let tools = create_tools_list();
        let result = ToolsListResult { tools };
        serde_json::to_value(result).map_err(|e| (INTERNAL_ERROR, e.to_string()))
    }

    fn handle_tools_call(&self, params: Option<Value>) -> Result<Value, (i32, String)> {
        let params: ToolCallParams = params
            .ok_or((INVALID_PARAMS, "Missing params".to_string()))
            .and_then(|p| {
                serde_json::from_value(p).map_err(|e| (INVALID_PARAMS, e.to_string()))
            })?;

        info!("Tool call: {}", params.name);

        let result = tools::dispatch_tool(&self.repo, &params.name, params.arguments);

        serde_json::to_value(result).map_err(|e| (INTERNAL_ERROR, e.to_string()))
    }

    fn handle_resources_list(&self) -> Result<Value, (i32, String)> {
        let resources = create_resources_list();
        let result = ResourcesListResult { resources };
        serde_json::to_value(result).map_err(|e| (INTERNAL_ERROR, e.to_string()))
    }

    fn handle_resources_read(&self, params: Option<Value>) -> Result<Value, (i32, String)> {
        let params: ResourceReadParams = params
            .ok_or((INVALID_PARAMS, "Missing params".to_string()))
            .and_then(|p| {
                serde_json::from_value(p).map_err(|e| (INVALID_PARAMS, e.to_string()))
            })?;

        info!("Resource read: {}", params.uri);

        let content = self.read_resource(&params.uri)?;

        let result = ResourceReadResult {
            contents: vec![ResourceContent {
                uri: params.uri,
                mime_type: Some("text/markdown".to_string()),
                text: Some(content),
            }],
        };

        serde_json::to_value(result).map_err(|e| (INTERNAL_ERROR, e.to_string()))
    }

    fn read_resource(&self, uri: &str) -> Result<String, (i32, String)> {
        match uri {
            "kb://registry" => self.read_registry_resource(),
            "kb://published" => self.read_published_index(),
            "kb://templates/research" => Ok(research_template().to_string()),
            "kb://templates/vetting" => Ok(vetting_template().to_string()),
            "kb://templates/refinement" => Ok(refinement_template().to_string()),
            _ if uri.starts_with("kb://item/") => {
                let id = uri.strip_prefix("kb://item/").unwrap();
                self.read_item_resource(id)
            }
            _ => Err((INVALID_PARAMS, format!("Unknown resource URI: {}", uri))),
        }
    }

    fn read_registry_resource(&self) -> Result<String, (i32, String)> {
        let items = self
            .repo
            .list_items(crate::domain::ListItemsParams::default())
            .map_err(|e| (INTERNAL_ERROR, e.to_string()))?;

        let mut md = String::from("# Knowledge Base Registry\n\n");
        md.push_str("| ID | Topic | State | Tags | Updated |\n");
        md.push_str("|-----|-------|-------|------|--------|\n");

        for item in items {
            md.push_str(&format!(
                "| {} | {} | {} | {} | {} |\n",
                item.id,
                item.topic,
                item.state,
                item.tags.join(", "),
                item.updated_at.format("%Y-%m-%d")
            ));
        }

        Ok(md)
    }

    fn read_published_index(&self) -> Result<String, (i32, String)> {
        let items = self
            .repo
            .list_items(crate::domain::ListItemsParams {
                state: Some(crate::domain::ItemState::Published),
                ..Default::default()
            })
            .map_err(|e| (INTERNAL_ERROR, e.to_string()))?;

        let mut md = String::from("# Published Knowledge Base Entries\n\n");

        if items.is_empty() {
            md.push_str("*No published entries yet.*\n");
        } else {
            for item in items {
                md.push_str(&format!(
                    "## [{}] {}\n",
                    item.id, item.topic
                ));
                if !item.tags.is_empty() {
                    md.push_str(&format!("**Tags**: {}\n", item.tags.join(", ")));
                }
                if let Some(confidence) = item.confidence_score {
                    md.push_str(&format!("**Confidence**: {}%\n", confidence));
                }
                md.push_str(&format!(
                    "**Published**: {}\n\n",
                    item.updated_at.format("%Y-%m-%d")
                ));
            }
        }

        Ok(md)
    }

    fn read_item_resource(&self, id: &str) -> Result<String, (i32, String)> {
        let item = self
            .repo
            .get_item(id)
            .map_err(|e| (INVALID_PARAMS, e.to_string()))?;

        let sources = self.repo.get_sources(id).unwrap_or_default();
        let transitions = self.repo.get_transitions(id).unwrap_or_default();

        let mut md = format!("# {}\n\n", item.topic);
        md.push_str(&format!("**ID**: {}\n", item.id));
        md.push_str(&format!("**State**: {}\n", item.state));

        if let Some(confidence) = item.confidence_score {
            md.push_str(&format!("**Confidence**: {}%\n", confidence));
        }

        if !item.tags.is_empty() {
            md.push_str(&format!("**Tags**: {}\n", item.tags.join(", ")));
        }

        md.push_str(&format!("**Created**: {}\n", item.created_at.format("%Y-%m-%d %H:%M")));
        md.push_str(&format!("**Updated**: {}\n\n", item.updated_at.format("%Y-%m-%d %H:%M")));

        if let Some(notes) = &item.notes {
            md.push_str(&format!("## Notes\n\n{}\n\n", notes));
        }

        if !sources.is_empty() {
            md.push_str("## Sources\n\n");
            for (i, source) in sources.iter().enumerate() {
                md.push_str(&format!(
                    "{}. **{}** ({})\n   - URL: {}\n",
                    i + 1,
                    source.title,
                    source.source_type.as_str(),
                    source.url
                ));
                if let Some(author) = &source.author_org {
                    md.push_str(&format!("   - Author/Org: {}\n", author));
                }
                if let Some(score) = source.authority_score {
                    md.push_str(&format!("   - Authority Score: {}/100\n", score));
                }
                md.push('\n');
            }
        }

        if !transitions.is_empty() {
            md.push_str("## History\n\n");
            for t in transitions {
                md.push_str(&format!(
                    "- {} → {} ({})\n",
                    t.from_state,
                    t.to_state,
                    t.timestamp.format("%Y-%m-%d %H:%M")
                ));
            }
        }

        // Include file contents if published
        if item.state == crate::domain::ItemState::Published {
            let config = self.repo.config();
            let filename = format!("{}.md", item.file_prefix());
            let file_path = config.published_path().join(&filename);

            if let Ok(content) = std::fs::read_to_string(&file_path) {
                md.push_str("\n---\n\n## Published Content\n\n");
                md.push_str(&content);
            }
        }

        Ok(md)
    }
}
