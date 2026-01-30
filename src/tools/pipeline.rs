use serde::Deserialize;
use serde_json::Value;

use crate::db::Repository;
use crate::domain::ItemState;
use crate::mcp::ToolCallResult;

pub fn get_pipeline_status(repo: &Repository) -> ToolCallResult {
    // Get counts by state
    let counts = match repo.get_state_counts() {
        Ok(c) => c,
        Err(e) => return ToolCallResult::error(format!("Failed to get state counts: {}", e)),
    };

    // Get stale items
    let stale_items = match repo.get_stale_items() {
        Ok(items) => items,
        Err(e) => return ToolCallResult::error(format!("Failed to get stale items: {}", e)),
    };

    // Build state summary
    let mut state_summary: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
    for state in ItemState::all() {
        let count = counts
            .iter()
            .find(|(s, _)| s == state)
            .map(|(_, c)| *c)
            .unwrap_or(0);
        state_summary.insert(state.as_str().to_string(), serde_json::json!(count));
    }

    // Calculate totals
    let total: i32 = counts.iter().map(|(_, c)| c).sum();
    let active: i32 = counts
        .iter()
        .filter(|(s, _)| !s.is_terminal())
        .map(|(_, c)| c)
        .sum();
    let completed: i32 = counts
        .iter()
        .filter(|(s, _)| *s == ItemState::Published)
        .map(|(_, c)| c)
        .sum();
    let rejected: i32 = counts
        .iter()
        .filter(|(s, _)| *s == ItemState::Rejected)
        .map(|(_, c)| c)
        .sum();

    // Work available by stage
    let work_available = serde_json::json!({
        "research": counts.iter().find(|(s, _)| *s == ItemState::ResearchNeeded).map(|(_, c)| *c).unwrap_or(0),
        "vetting": counts.iter().find(|(s, _)| *s == ItemState::ResearchComplete).map(|(_, c)| *c).unwrap_or(0),
        "refinement": counts.iter().find(|(s, _)| *s == ItemState::VettingComplete).map(|(_, c)| *c).unwrap_or(0),
    });

    let stale_threshold = repo.config().stale_threshold_days;

    ToolCallResult::json(&serde_json::json!({
        "summary": {
            "total": total,
            "active": active,
            "completed": completed,
            "rejected": rejected
        },
        "by_state": state_summary,
        "work_available": work_available,
        "stale_items": {
            "count": stale_items.len(),
            "threshold_days": stale_threshold,
            "items": stale_items.iter().map(|i| serde_json::json!({
                "id": i.id,
                "topic": i.topic,
                "state": i.state.as_str(),
                "updated_at": i.updated_at.to_rfc3339()
            })).collect::<Vec<_>>()
        }
    }))
}

#[derive(Deserialize)]
struct GetNextWorkArgs {
    stage: String,
}

pub fn get_next_work(repo: &Repository, args: Value) -> ToolCallResult {
    let args: GetNextWorkArgs = match serde_json::from_value(args) {
        Ok(a) => a,
        Err(e) => return ToolCallResult::error(format!("Invalid arguments: {}", e)),
    };

    match repo.get_next_work(&args.stage) {
        Ok(Some(item)) => {
            let action = match args.stage.as_str() {
                "research" => "kb_start_research",
                "vetting" => "kb_start_vetting",
                "refinement" => "kb_start_refinement",
                _ => "unknown",
            };

            ToolCallResult::json(&serde_json::json!({
                "found": true,
                "item": item,
                "suggested_action": action,
                "message": format!("Found item '{}' ready for {}", item.id, args.stage)
            }))
        }
        Ok(None) => ToolCallResult::json(&serde_json::json!({
            "found": false,
            "message": format!("No items available for {} stage", args.stage)
        })),
        Err(e) => ToolCallResult::error(format!("{}", e)),
    }
}
