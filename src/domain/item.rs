use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::state::ItemState;
use super::source::Source;

/// A knowledge base item representing a topic being researched
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    /// Unique identifier (e.g., "KB-001")
    pub id: String,

    /// The topic being researched
    pub topic: String,

    /// Current state in the pipeline
    pub state: ItemState,

    /// Optional confidence score from vetting (0-100)
    pub confidence_score: Option<i32>,

    /// Free-form notes about the item
    pub notes: Option<String>,

    /// Tags for categorization
    pub tags: Vec<String>,

    /// Who currently has this item claimed (for multi-session awareness)
    pub assigned_to: Option<String>,

    /// When the item was created
    pub created_at: DateTime<Utc>,

    /// When the item was last updated
    pub updated_at: DateTime<Utc>,
}

/// Full item details including associated sources and files
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemDetails {
    #[serde(flatten)]
    pub item: Item,

    /// Sources associated with this item
    pub sources: Vec<Source>,

    /// Files associated with this item
    pub files: Vec<FileInfo>,

    /// State transition history
    pub transitions: Vec<StateTransition>,
}

/// Information about a file associated with an item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileInfo {
    /// File path relative to storage root
    pub path: String,

    /// Which folder the file is in (raw, vetted, published)
    pub folder: String,

    /// File size in bytes
    pub size: u64,

    /// Last modified time
    pub modified_at: DateTime<Utc>,
}

/// Record of a state transition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateTransition {
    /// Previous state
    pub from_state: ItemState,

    /// New state
    pub to_state: ItemState,

    /// When the transition occurred
    pub timestamp: DateTime<Utc>,

    /// Who performed the transition
    pub agent_id: Option<String>,

    /// Notes about the transition
    pub notes: Option<String>,
}

/// Parameters for creating a new item
#[derive(Debug, Clone, Deserialize)]
pub struct CreateItemParams {
    /// The topic to research
    pub topic: String,

    /// Optional tags
    #[serde(default)]
    pub tags: Vec<String>,

    /// Optional initial notes
    pub notes: Option<String>,
}

/// Parameters for updating an item's metadata
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateItemParams {
    /// New topic (if changing)
    pub topic: Option<String>,

    /// New tags (if changing)
    pub tags: Option<Vec<String>>,

    /// New notes (if changing)
    pub notes: Option<String>,
}

/// Parameters for listing items with filters
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ListItemsParams {
    /// Filter by state
    pub state: Option<ItemState>,

    /// Filter by tag (items must have this tag)
    pub tag: Option<String>,

    /// Maximum number of items to return
    pub limit: Option<i32>,

    /// Number of items to skip
    pub offset: Option<i32>,
}

impl Item {
    /// Generate the next item ID given the current max ID number
    pub fn generate_id(next_num: i32) -> String {
        format!("KB-{:03}", next_num)
    }

    /// Create a slug from the topic for use in filenames
    pub fn slug(&self) -> String {
        self.topic
            .to_lowercase()
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .split('-')
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("-")
            .chars()
            .take(50)
            .collect()
    }

    /// Get the filename prefix for this item's files
    pub fn file_prefix(&self) -> String {
        format!("{}-{}", self.id.to_lowercase(), self.slug())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_id() {
        assert_eq!(Item::generate_id(1), "KB-001");
        assert_eq!(Item::generate_id(42), "KB-042");
        assert_eq!(Item::generate_id(999), "KB-999");
        assert_eq!(Item::generate_id(1000), "KB-1000");
    }

    #[test]
    fn test_slug() {
        let item = Item {
            id: "KB-001".to_string(),
            topic: "Anthropic's Agent Patterns".to_string(),
            state: ItemState::ResearchNeeded,
            confidence_score: None,
            notes: None,
            tags: vec![],
            assigned_to: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        assert_eq!(item.slug(), "anthropic-s-agent-patterns");
    }

    #[test]
    fn test_file_prefix() {
        let item = Item {
            id: "KB-001".to_string(),
            topic: "Test Topic".to_string(),
            state: ItemState::ResearchNeeded,
            confidence_score: None,
            notes: None,
            tags: vec![],
            assigned_to: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        assert_eq!(item.file_prefix(), "kb-001-test-topic");
    }
}
