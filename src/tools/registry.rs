use serde::Deserialize;
use serde_json::Value;

use crate::db::Repository;
use crate::domain::{CreateItemParams, ItemState, ListItemsParams, UpdateItemParams};
use crate::mcp::ToolCallResult;

#[derive(Deserialize)]
struct CreateItemArgs {
    topic: String,
    #[serde(default)]
    tags: Vec<String>,
    notes: Option<String>,
}

pub fn create_item(repo: &Repository, args: Value) -> ToolCallResult {
    let args: CreateItemArgs = match serde_json::from_value(args) {
        Ok(a) => a,
        Err(e) => return ToolCallResult::error(format!("Invalid arguments: {}", e)),
    };

    match repo.create_item(CreateItemParams {
        topic: args.topic,
        tags: args.tags,
        notes: args.notes,
    }) {
        Ok(item) => ToolCallResult::json(&item),
        Err(e) => ToolCallResult::error(format!("Failed to create item: {}", e)),
    }
}

#[derive(Deserialize)]
struct ListItemsArgs {
    state: Option<String>,
    tag: Option<String>,
    limit: Option<i32>,
    offset: Option<i32>,
}

pub fn list_items(repo: &Repository, args: Value) -> ToolCallResult {
    let args: ListItemsArgs = match serde_json::from_value(args) {
        Ok(a) => a,
        Err(e) => return ToolCallResult::error(format!("Invalid arguments: {}", e)),
    };

    let state = args
        .state
        .as_ref()
        .and_then(|s| ItemState::from_str(s));

    match repo.list_items(ListItemsParams {
        state,
        tag: args.tag,
        limit: args.limit,
        offset: args.offset,
    }) {
        Ok(items) => ToolCallResult::json(&items),
        Err(e) => ToolCallResult::error(format!("Failed to list items: {}", e)),
    }
}

#[derive(Deserialize)]
struct GetItemArgs {
    id: String,
}

pub fn get_item(repo: &Repository, args: Value) -> ToolCallResult {
    let args: GetItemArgs = match serde_json::from_value(args) {
        Ok(a) => a,
        Err(e) => return ToolCallResult::error(format!("Invalid arguments: {}", e)),
    };

    // Get the item
    let item = match repo.get_item(&args.id) {
        Ok(item) => item,
        Err(e) => return ToolCallResult::error(format!("{}", e)),
    };

    // Get sources
    let sources = repo.get_sources(&args.id).unwrap_or_default();

    // Get transitions
    let transitions = repo.get_transitions(&args.id).unwrap_or_default();

    // Get files
    let files = list_item_files(repo, &args.id);

    let details = serde_json::json!({
        "item": item,
        "sources": sources,
        "transitions": transitions,
        "files": files,
    });

    ToolCallResult::json(&details)
}

/// Helper to list files for an item
fn list_item_files(repo: &Repository, item_id: &str) -> Vec<serde_json::Value> {
    let config = repo.config();
    let prefix = item_id.to_lowercase();
    let mut files = Vec::new();

    for folder in &["raw", "vetted", "published"] {
        let folder_path = config.folder_path(folder);
        if let Ok(entries) = std::fs::read_dir(&folder_path) {
            for entry in entries.flatten() {
                let filename = entry.file_name().to_string_lossy().to_string();
                if filename.to_lowercase().starts_with(&prefix) {
                    if let Ok(metadata) = entry.metadata() {
                        files.push(serde_json::json!({
                            "path": format!("{}/{}", folder, filename),
                            "folder": folder,
                            "size": metadata.len(),
                            "modified_at": metadata.modified()
                                .map(|t| chrono::DateTime::<chrono::Utc>::from(t).to_rfc3339())
                                .unwrap_or_default(),
                        }));
                    }
                }
            }
        }
    }

    files
}

#[derive(Deserialize)]
struct UpdateItemArgs {
    id: String,
    topic: Option<String>,
    tags: Option<Vec<String>>,
    notes: Option<String>,
}

pub fn update_item(repo: &Repository, args: Value) -> ToolCallResult {
    let args: UpdateItemArgs = match serde_json::from_value(args) {
        Ok(a) => a,
        Err(e) => return ToolCallResult::error(format!("Invalid arguments: {}", e)),
    };

    match repo.update_item(
        &args.id,
        UpdateItemParams {
            topic: args.topic,
            tags: args.tags,
            notes: args.notes,
        },
    ) {
        Ok(item) => ToolCallResult::json(&item),
        Err(e) => ToolCallResult::error(format!("{}", e)),
    }
}
