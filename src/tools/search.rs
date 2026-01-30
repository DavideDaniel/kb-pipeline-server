use serde::Deserialize;
use serde_json::Value;

use crate::db::Repository;
use crate::mcp::ToolCallResult;

#[derive(Deserialize)]
struct SearchArgs {
    query: String,
}

pub fn search(repo: &Repository, args: Value) -> ToolCallResult {
    let args: SearchArgs = match serde_json::from_value(args) {
        Ok(a) => a,
        Err(e) => return ToolCallResult::error(format!("Invalid arguments: {}", e)),
    };

    if args.query.trim().is_empty() {
        return ToolCallResult::error("Search query cannot be empty".to_string());
    }

    match repo.search_items(&args.query) {
        Ok(items) => ToolCallResult::json(&serde_json::json!({
            "query": args.query,
            "count": items.len(),
            "items": items
        })),
        Err(e) => ToolCallResult::error(format!("Search failed: {}", e)),
    }
}

#[derive(Deserialize)]
struct GetRelatedItemsArgs {
    id: String,
    #[serde(default = "default_limit")]
    limit: i32,
}

fn default_limit() -> i32 {
    5
}

pub fn get_related_items(repo: &Repository, args: Value) -> ToolCallResult {
    let args: GetRelatedItemsArgs = match serde_json::from_value(args) {
        Ok(a) => a,
        Err(e) => return ToolCallResult::error(format!("Invalid arguments: {}", e)),
    };

    // First get the source item to show its tags
    let source_item = match repo.get_item(&args.id) {
        Ok(item) => item,
        Err(e) => return ToolCallResult::error(format!("{}", e)),
    };

    match repo.get_related_items(&args.id, args.limit) {
        Ok(items) => ToolCallResult::json(&serde_json::json!({
            "source_item": {
                "id": source_item.id,
                "topic": source_item.topic,
                "tags": source_item.tags
            },
            "related_count": items.len(),
            "related_items": items.iter().map(|i| serde_json::json!({
                "id": i.id,
                "topic": i.topic,
                "state": i.state.as_str(),
                "tags": i.tags,
                "shared_tags": i.tags.iter()
                    .filter(|t| source_item.tags.contains(t))
                    .collect::<Vec<_>>()
            })).collect::<Vec<_>>()
        })),
        Err(e) => ToolCallResult::error(format!("{}", e)),
    }
}
