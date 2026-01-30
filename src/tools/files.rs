use serde::Deserialize;
use serde_json::Value;
use std::fs;

use crate::db::Repository;
use crate::domain::ItemState;
use crate::mcp::ToolCallResult;

#[derive(Deserialize)]
struct ReadFileArgs {
    path: String,
}

pub fn read_file(repo: &Repository, args: Value) -> ToolCallResult {
    let args: ReadFileArgs = match serde_json::from_value(args) {
        Ok(a) => a,
        Err(e) => return ToolCallResult::error(format!("Invalid arguments: {}", e)),
    };

    let config = repo.config();
    let full_path = config.storage_path.join(&args.path);

    // Security: ensure path is within storage
    if !full_path.starts_with(&config.storage_path) {
        return ToolCallResult::error("Path must be within the knowledge base storage directory".to_string());
    }

    match fs::read_to_string(&full_path) {
        Ok(content) => ToolCallResult::json(&serde_json::json!({
            "path": args.path,
            "content": content
        })),
        Err(e) => ToolCallResult::error(format!("Failed to read file: {}", e)),
    }
}

#[derive(Deserialize)]
struct WriteFileArgs {
    item_id: String,
    folder: String,
    filename: String,
    content: String,
}

pub fn write_file(repo: &Repository, args: Value) -> ToolCallResult {
    let args: WriteFileArgs = match serde_json::from_value(args) {
        Ok(a) => a,
        Err(e) => return ToolCallResult::error(format!("Invalid arguments: {}", e)),
    };

    // Validate folder
    if !["raw", "vetted", "published"].contains(&args.folder.as_str()) {
        return ToolCallResult::error(format!(
            "Invalid folder '{}'. Must be 'raw', 'vetted', or 'published'.",
            args.folder
        ));
    }

    // Get item to check state
    let item = match repo.get_item(&args.item_id) {
        Ok(item) => item,
        Err(e) => return ToolCallResult::error(format!("{}", e)),
    };

    // Check folder permissions based on state
    let allowed_folder = match item.state {
        ItemState::ResearchInProgress | ItemState::ResearchComplete => Some("raw"),
        ItemState::VettingInProgress | ItemState::VettingComplete => Some("vetted"),
        ItemState::RefinementInProgress | ItemState::Published => Some("published"),
        _ => None,
    };

    match allowed_folder {
        Some(folder) if folder == args.folder => {}
        Some(expected) => {
            return ToolCallResult::error(format!(
                "Cannot write to '{}' folder when item is in state '{}'. Expected folder: '{}'.",
                args.folder, item.state, expected
            ));
        }
        None => {
            return ToolCallResult::error(format!(
                "Cannot write files when item is in state '{}'.",
                item.state
            ));
        }
    }

    let config = repo.config();
    let folder_path = config.folder_path(&args.folder);
    let file_path = folder_path.join(&args.filename);

    // Security: ensure path is within storage
    if !file_path.starts_with(&config.storage_path) {
        return ToolCallResult::error("Path must be within the knowledge base storage directory".to_string());
    }

    // Ensure filename starts with item ID
    if !args.filename.to_lowercase().starts_with(&args.item_id.to_lowercase()) {
        return ToolCallResult::error(format!(
            "Filename must start with item ID '{}'. Got: '{}'",
            args.item_id, args.filename
        ));
    }

    match fs::write(&file_path, &args.content) {
        Ok(_) => ToolCallResult::json(&serde_json::json!({
            "path": format!("{}/{}", args.folder, args.filename),
            "size": args.content.len(),
            "message": "File written successfully"
        })),
        Err(e) => ToolCallResult::error(format!("Failed to write file: {}", e)),
    }
}

#[derive(Deserialize)]
struct ListFilesArgs {
    item_id: Option<String>,
    folder: Option<String>,
}

pub fn list_files(repo: &Repository, args: Value) -> ToolCallResult {
    let args: ListFilesArgs = match serde_json::from_value(args) {
        Ok(a) => a,
        Err(e) => return ToolCallResult::error(format!("Invalid arguments: {}", e)),
    };

    let config = repo.config();
    let folders = match &args.folder {
        Some(f) => vec![f.as_str()],
        None => vec!["raw", "vetted", "published"],
    };

    let mut files = Vec::new();

    for folder in folders {
        let folder_path = config.folder_path(folder);
        if !folder_path.exists() {
            continue;
        }

        if let Ok(entries) = fs::read_dir(&folder_path) {
            for entry in entries.flatten() {
                let filename = entry.file_name().to_string_lossy().to_string();

                // Filter by item_id if specified
                if let Some(ref item_id) = args.item_id {
                    if !filename.to_lowercase().starts_with(&item_id.to_lowercase()) {
                        continue;
                    }
                }

                if let Ok(metadata) = entry.metadata() {
                    files.push(serde_json::json!({
                        "path": format!("{}/{}", folder, filename),
                        "folder": folder,
                        "filename": filename,
                        "size": metadata.len(),
                        "modified_at": metadata.modified()
                            .map(|t| chrono::DateTime::<chrono::Utc>::from(t).to_rfc3339())
                            .unwrap_or_default(),
                    }));
                }
            }
        }
    }

    ToolCallResult::json(&serde_json::json!({
        "files": files,
        "count": files.len()
    }))
}
