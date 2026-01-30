use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;

use crate::db::Repository;
use crate::domain::{AddSourceParams, ItemState, SourceType};
use crate::mcp::ToolCallResult;

#[derive(Deserialize)]
struct StartResearchArgs {
    id: String,
    agent_id: Option<String>,
}

pub fn start_research(repo: &Repository, args: Value) -> ToolCallResult {
    let args: StartResearchArgs = match serde_json::from_value(args) {
        Ok(a) => a,
        Err(e) => return ToolCallResult::error(format!("Invalid arguments: {}", e)),
    };

    let agent_id = args.agent_id.as_deref().unwrap_or("claude");

    // Get current item
    let item = match repo.get_item(&args.id) {
        Ok(item) => item,
        Err(e) => return ToolCallResult::error(format!("{}", e)),
    };

    // Check valid starting states
    if item.state != ItemState::ResearchNeeded && item.state != ItemState::NeedsMoreResearch {
        return ToolCallResult::error(format!(
            "Cannot start research: item is in state '{}'. Must be 'research-needed' or 'needs-more-research'.",
            item.state
        ));
    }

    // Assign and transition
    if let Err(e) = repo.assign_item(&args.id, agent_id) {
        return ToolCallResult::error(format!("{}", e));
    }

    match repo.transition_item(
        &args.id,
        ItemState::ResearchInProgress,
        Some(agent_id),
        Some("Research started"),
    ) {
        Ok(item) => ToolCallResult::json(&serde_json::json!({
            "item": item,
            "message": "Research started. Collect sources and call kb_complete_research when done.",
            "next_action": "kb_complete_research"
        })),
        Err(e) => ToolCallResult::error(format!("{}", e)),
    }
}

#[derive(Deserialize)]
struct SourceInput {
    url: String,
    title: String,
    #[serde(default = "default_source_type")]
    source_type: String,
    author_org: Option<String>,
    published_date: Option<String>,
    notes: Option<String>,
}

fn default_source_type() -> String {
    "other".to_string()
}

#[derive(Deserialize)]
struct CompleteResearchArgs {
    id: String,
    sources: Vec<SourceInput>,
    file_content: String,
    notes: Option<String>,
}

pub fn complete_research(repo: &Repository, args: Value) -> ToolCallResult {
    let args: CompleteResearchArgs = match serde_json::from_value(args) {
        Ok(a) => a,
        Err(e) => return ToolCallResult::error(format!("Invalid arguments: {}", e)),
    };

    // Get current item
    let item = match repo.get_item(&args.id) {
        Ok(item) => item,
        Err(e) => return ToolCallResult::error(format!("{}", e)),
    };

    // Verify state
    if item.state != ItemState::ResearchInProgress {
        return ToolCallResult::error(format!(
            "Cannot complete research: item is in state '{}'. Must be 'research-in-progress'.",
            item.state
        ));
    }

    // Quality gate: minimum sources
    let min_sources = repo.config().min_sources_for_vetting;
    if (args.sources.len() as i32) < min_sources {
        return ToolCallResult::error(format!(
            "Quality gate failed: need at least {} sources, got {}",
            min_sources,
            args.sources.len()
        ));
    }

    // Quality gate: all sources must have URLs
    let missing_urls: Vec<_> = args
        .sources
        .iter()
        .enumerate()
        .filter(|(_, s)| s.url.is_empty())
        .map(|(i, _)| i + 1)
        .collect();

    if !missing_urls.is_empty() {
        return ToolCallResult::error(format!(
            "Quality gate failed: sources {} are missing URLs",
            missing_urls
                .iter()
                .map(|i| i.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }

    // Add sources
    for source in &args.sources {
        if let Err(e) = repo.add_source(
            &args.id,
            AddSourceParams {
                url: source.url.clone(),
                title: source.title.clone(),
                source_type: SourceType::from_str(&source.source_type).unwrap_or(SourceType::Other),
                author_org: source.author_org.clone(),
                published_date: source.published_date.clone(),
                notes: source.notes.clone(),
            },
        ) {
            return ToolCallResult::error(format!("Failed to add source: {}", e));
        }
    }

    // Write research file
    let config = repo.config();
    let filename = format!("{}.md", item.file_prefix());
    let file_path = config.raw_path().join(&filename);

    if let Err(e) = std::fs::write(&file_path, &args.file_content) {
        return ToolCallResult::error(format!("Failed to write file: {}", e));
    }

    // Transition
    match repo.transition_item(
        &args.id,
        ItemState::ResearchComplete,
        item.assigned_to.as_deref(),
        args.notes.as_deref(),
    ) {
        Ok(item) => {
            // Unassign after completion
            let _ = repo.unassign_item(&args.id);

            ToolCallResult::json(&serde_json::json!({
                "item": item,
                "quality_gate_passed": true,
                "sources_added": args.sources.len(),
                "file_written": format!("raw/{}", filename),
                "message": "Research complete. Ready for vetting.",
                "next_action": "kb_start_vetting"
            }))
        }
        Err(e) => ToolCallResult::error(format!("{}", e)),
    }
}

#[derive(Deserialize)]
struct StartVettingArgs {
    id: String,
    agent_id: Option<String>,
}

pub fn start_vetting(repo: &Repository, args: Value) -> ToolCallResult {
    let args: StartVettingArgs = match serde_json::from_value(args) {
        Ok(a) => a,
        Err(e) => return ToolCallResult::error(format!("Invalid arguments: {}", e)),
    };

    let agent_id = args.agent_id.as_deref().unwrap_or("claude");

    // Get current item
    let item = match repo.get_item(&args.id) {
        Ok(item) => item,
        Err(e) => return ToolCallResult::error(format!("{}", e)),
    };

    if item.state != ItemState::ResearchComplete {
        return ToolCallResult::error(format!(
            "Cannot start vetting: item is in state '{}'. Must be 'research-complete'.",
            item.state
        ));
    }

    // Assign and transition
    if let Err(e) = repo.assign_item(&args.id, agent_id) {
        return ToolCallResult::error(format!("{}", e));
    }

    // Get sources for context
    let sources = repo.get_sources(&args.id).unwrap_or_default();

    match repo.transition_item(
        &args.id,
        ItemState::VettingInProgress,
        Some(agent_id),
        Some("Vetting started"),
    ) {
        Ok(item) => ToolCallResult::json(&serde_json::json!({
            "item": item,
            "sources": sources,
            "message": "Vetting started. Verify sources and set confidence score.",
            "next_action": "kb_complete_vetting"
        })),
        Err(e) => ToolCallResult::error(format!("{}", e)),
    }
}

#[derive(Deserialize)]
struct CompleteVettingArgs {
    id: String,
    confidence_score: i32,
    #[serde(default)]
    source_authority_scores: HashMap<String, i32>,
    outcome: String,
    file_content: Option<String>,
    notes: Option<String>,
}

pub fn complete_vetting(repo: &Repository, args: Value) -> ToolCallResult {
    let args: CompleteVettingArgs = match serde_json::from_value(args) {
        Ok(a) => a,
        Err(e) => return ToolCallResult::error(format!("Invalid arguments: {}", e)),
    };

    // Validate outcome
    let outcome = match args.outcome.as_str() {
        "approved" => "approved",
        "rejected" => "rejected",
        "needs-more-research" => "needs-more-research",
        _ => {
            return ToolCallResult::error(format!(
                "Invalid outcome '{}'. Must be 'approved', 'rejected', or 'needs-more-research'.",
                args.outcome
            ))
        }
    };

    // Get current item
    let item = match repo.get_item(&args.id) {
        Ok(item) => item,
        Err(e) => return ToolCallResult::error(format!("{}", e)),
    };

    if item.state != ItemState::VettingInProgress {
        return ToolCallResult::error(format!(
            "Cannot complete vetting: item is in state '{}'. Must be 'vetting-in-progress'.",
            item.state
        ));
    }

    // Set confidence score
    if let Err(e) = repo.set_confidence_score(&args.id, args.confidence_score) {
        return ToolCallResult::error(format!("Failed to set confidence score: {}", e));
    }

    // Set source authority scores
    for (source_id_str, score) in &args.source_authority_scores {
        if let Ok(source_id) = source_id_str.parse::<i64>() {
            let _ = repo.set_source_authority(source_id, *score);
        }
    }

    // Quality gate for approval
    let min_confidence = repo.config().min_confidence_for_refinement;
    if outcome == "approved" && args.confidence_score < min_confidence {
        return ToolCallResult::json(&serde_json::json!({
            "quality_gate_passed": false,
            "confidence_score": args.confidence_score,
            "required_confidence": min_confidence,
            "message": format!(
                "Quality gate failed: confidence score {} is below required {}. Item remains in vetting-in-progress.",
                args.confidence_score, min_confidence
            ),
            "suggestion": "Either increase confidence through more verification or set outcome to 'needs-more-research'."
        }));
    }

    // Determine target state
    let target_state = match outcome {
        "approved" => ItemState::VettingComplete,
        "rejected" => ItemState::Rejected,
        "needs-more-research" => ItemState::NeedsMoreResearch,
        _ => unreachable!(),
    };

    // Write vetting file if content provided
    if let Some(content) = &args.file_content {
        let config = repo.config();
        let filename = format!("{}-vetting.md", item.file_prefix());
        let file_path = config.vetted_path().join(&filename);

        if let Err(e) = std::fs::write(&file_path, content) {
            return ToolCallResult::error(format!("Failed to write vetting file: {}", e));
        }
    }

    // Transition
    match repo.transition_item(
        &args.id,
        target_state,
        item.assigned_to.as_deref(),
        args.notes.as_deref(),
    ) {
        Ok(item) => {
            let _ = repo.unassign_item(&args.id);

            let (message, next_action) = match outcome {
                "approved" => (
                    "Vetting complete. Ready for refinement.",
                    Some("kb_start_refinement"),
                ),
                "rejected" => ("Item rejected. No further action.", None),
                "needs-more-research" => (
                    "Sent back for more research.",
                    Some("kb_start_research"),
                ),
                _ => unreachable!(),
            };

            ToolCallResult::json(&serde_json::json!({
                "item": item,
                "quality_gate_passed": true,
                "outcome": outcome,
                "confidence_score": args.confidence_score,
                "message": message,
                "next_action": next_action
            }))
        }
        Err(e) => ToolCallResult::error(format!("{}", e)),
    }
}

#[derive(Deserialize)]
struct StartRefinementArgs {
    id: String,
    agent_id: Option<String>,
}

pub fn start_refinement(repo: &Repository, args: Value) -> ToolCallResult {
    let args: StartRefinementArgs = match serde_json::from_value(args) {
        Ok(a) => a,
        Err(e) => return ToolCallResult::error(format!("Invalid arguments: {}", e)),
    };

    let agent_id = args.agent_id.as_deref().unwrap_or("claude");

    // Get current item
    let item = match repo.get_item(&args.id) {
        Ok(item) => item,
        Err(e) => return ToolCallResult::error(format!("{}", e)),
    };

    if item.state != ItemState::VettingComplete {
        return ToolCallResult::error(format!(
            "Cannot start refinement: item is in state '{}'. Must be 'vetting-complete'.",
            item.state
        ));
    }

    // Assign and transition
    if let Err(e) = repo.assign_item(&args.id, agent_id) {
        return ToolCallResult::error(format!("{}", e));
    }

    // Get sources and files for context
    let sources = repo.get_sources(&args.id).unwrap_or_default();

    match repo.transition_item(
        &args.id,
        ItemState::RefinementInProgress,
        Some(agent_id),
        Some("Refinement started"),
    ) {
        Ok(item) => ToolCallResult::json(&serde_json::json!({
            "item": item,
            "sources": sources,
            "message": "Refinement started. Synthesize into final published format.",
            "next_action": "kb_complete_refinement"
        })),
        Err(e) => ToolCallResult::error(format!("{}", e)),
    }
}

#[derive(Deserialize)]
struct CompleteRefinementArgs {
    id: String,
    file_content: String,
    notes: Option<String>,
}

pub fn complete_refinement(repo: &Repository, args: Value) -> ToolCallResult {
    let args: CompleteRefinementArgs = match serde_json::from_value(args) {
        Ok(a) => a,
        Err(e) => return ToolCallResult::error(format!("Invalid arguments: {}", e)),
    };

    // Get current item
    let item = match repo.get_item(&args.id) {
        Ok(item) => item,
        Err(e) => return ToolCallResult::error(format!("{}", e)),
    };

    if item.state != ItemState::RefinementInProgress {
        return ToolCallResult::error(format!(
            "Cannot complete refinement: item is in state '{}'. Must be 'refinement-in-progress'.",
            item.state
        ));
    }

    // Write published file
    let config = repo.config();
    let filename = format!("{}.md", item.file_prefix());
    let file_path = config.published_path().join(&filename);

    if let Err(e) = std::fs::write(&file_path, &args.file_content) {
        return ToolCallResult::error(format!("Failed to write published file: {}", e));
    }

    // Transition to published
    match repo.transition_item(
        &args.id,
        ItemState::Published,
        item.assigned_to.as_deref(),
        args.notes.as_deref(),
    ) {
        Ok(item) => {
            let _ = repo.unassign_item(&args.id);

            ToolCallResult::json(&serde_json::json!({
                "item": item,
                "file_written": format!("published/{}", filename),
                "message": "Item published successfully!",
                "resource_uri": format!("kb://item/{}", item.id)
            }))
        }
        Err(e) => ToolCallResult::error(format!("{}", e)),
    }
}
