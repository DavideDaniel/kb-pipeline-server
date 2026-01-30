use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

/// Type of source material
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceType {
    Blog,
    Docs,
    Paper,
    Repo,
    Video,
    Other,
}

impl SourceType {
    pub fn as_str(&self) -> &'static str {
        match self {
            SourceType::Blog => "blog",
            SourceType::Docs => "docs",
            SourceType::Paper => "paper",
            SourceType::Repo => "repo",
            SourceType::Video => "video",
            SourceType::Other => "other",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "blog" => Some(SourceType::Blog),
            "docs" => Some(SourceType::Docs),
            "paper" => Some(SourceType::Paper),
            "repo" => Some(SourceType::Repo),
            "video" => Some(SourceType::Video),
            "other" => Some(SourceType::Other),
            _ => None,
        }
    }
}

/// A source of information for a knowledge base item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Source {
    /// Unique source ID
    pub id: i64,

    /// The item this source belongs to
    pub item_id: String,

    /// URL of the source
    pub url: String,

    /// Title of the source
    pub title: String,

    /// Type of source
    pub source_type: SourceType,

    /// Author or organization
    pub author_org: Option<String>,

    /// Publication date
    pub published_date: Option<NaiveDate>,

    /// Date the source was accessed/retrieved
    pub accessed_date: Option<NaiveDate>,

    /// Authority score assigned during vetting (0-100)
    pub authority_score: Option<i32>,

    /// Notes about this source
    pub notes: Option<String>,

    /// When this source was added
    pub created_at: DateTime<Utc>,
}

/// Parameters for adding a source to an item
#[derive(Debug, Clone, Deserialize)]
pub struct AddSourceParams {
    /// URL of the source (required)
    pub url: String,

    /// Title of the source (required)
    pub title: String,

    /// Type of source (defaults to Other)
    #[serde(default = "default_source_type")]
    pub source_type: SourceType,

    /// Author or organization
    pub author_org: Option<String>,

    /// Publication date (YYYY-MM-DD)
    pub published_date: Option<String>,

    /// Notes about this source
    pub notes: Option<String>,
}

fn default_source_type() -> SourceType {
    SourceType::Other
}

impl AddSourceParams {
    /// Parse the published_date string into a NaiveDate
    pub fn parsed_published_date(&self) -> Option<NaiveDate> {
        self.published_date
            .as_ref()
            .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
    }
}
