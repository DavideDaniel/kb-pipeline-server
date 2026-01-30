mod registry;
mod transitions;
mod files;
mod pipeline;
mod search;

use serde_json::Value;
use crate::db::Repository;
use crate::mcp::ToolCallResult;

/// Dispatch a tool call to the appropriate handler
pub fn dispatch_tool(repo: &Repository, name: &str, args: Option<Value>) -> ToolCallResult {
    let args = args.unwrap_or(Value::Null);

    match name {
        // Registry tools
        "kb_create_item" => registry::create_item(repo, args),
        "kb_list_items" => registry::list_items(repo, args),
        "kb_get_item" => registry::get_item(repo, args),
        "kb_update_item" => registry::update_item(repo, args),

        // Transition tools
        "kb_start_research" => transitions::start_research(repo, args),
        "kb_complete_research" => transitions::complete_research(repo, args),
        "kb_start_vetting" => transitions::start_vetting(repo, args),
        "kb_complete_vetting" => transitions::complete_vetting(repo, args),
        "kb_start_refinement" => transitions::start_refinement(repo, args),
        "kb_complete_refinement" => transitions::complete_refinement(repo, args),

        // File tools
        "kb_read_file" => files::read_file(repo, args),
        "kb_write_file" => files::write_file(repo, args),
        "kb_list_files" => files::list_files(repo, args),

        // Pipeline tools
        "kb_get_pipeline_status" => pipeline::get_pipeline_status(repo),
        "kb_get_next_work" => pipeline::get_next_work(repo, args),

        // Search tools
        "kb_search" => search::search(repo, args),
        "kb_get_related_items" => search::get_related_items(repo, args),

        _ => ToolCallResult::error(format!("Unknown tool: {}", name)),
    }
}
